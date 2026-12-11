//! A folder outside the application, granted through the platform's picker
//! (iOS), is reached again through the grant the index keeps for it.
//!
//! The platform is a fake here: a closure that answers what iOS answers when a
//! security-scoped bookmark is resolved. The rules under test are the core's:
//! a stale grant is replaced by the renewed one, a folder the grant finds
//! somewhere else opens as the same workspace and says where it was, and a
//! grant that names nothing keeps the entry and asks for the folder again. The
//! picker, the bookmark and the access itself are the shell's, and are checked
//! in the Simulator (`docs/IOS-0.4.md`).

use notes_core::{BookmarkResolution, WorkspaceService};
use notes_model::{CoreError, RelPath, UnavailableReason};
use std::path::{Path, PathBuf};

fn rel(s: &str) -> RelPath {
    RelPath::parse(s).unwrap()
}

fn canonical(p: &Path) -> String {
    std::fs::canonicalize(p).unwrap().display().to_string()
}

/// The grant the index keeps for the workspace at `root`, as hex, read from
/// the file the application writes.
fn kept_grant(data: &Path) -> Option<String> {
    let raw = std::fs::read(data.join("workspaces.json")).unwrap();
    let index: serde_json::Value = serde_json::from_slice(&raw).unwrap();
    index["workspaces"][0]["bookmark"]
        .as_str()
        .map(str::to_string)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Everything in the user's folder, with its bytes, so that nothing the core
/// did can have written into it unnoticed.
fn snapshot(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out: Vec<_> = std::fs::read_dir(root)
        .unwrap()
        .map(|e| {
            let path = e.unwrap().path();
            let bytes = std::fs::read(&path).unwrap();
            (path.file_name().unwrap().into(), bytes)
        })
        .collect();
    out.sort();
    out
}

#[test]
fn a_granted_folder_is_renewed_followed_and_never_forgotten() {
    let device = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let first = device.path().join("Notas");
    std::fs::create_dir(&first).unwrap();
    std::fs::write(first.join("hoje.md"), "# Hoje\r\nsem fim de linha").unwrap();
    let before = snapshot(&first);

    // Picked: the grant comes with the folder and is kept in the index.
    let (id, note) = {
        let mut svc = WorkspaceService::with_data_dir(data.path()).unwrap();
        let info = svc.open_granted_workspace(&first, b"grant-1").unwrap();
        assert_eq!(info.moved_from, None);
        let note = svc.open_note(&rel("hoje.md")).unwrap().note_id;
        svc.close_workspace(&[]).unwrap();
        (info.id, note)
    };
    assert_eq!(kept_grant(data.path()), Some(hex(b"grant-1")));

    // Stale: the platform still finds the folder where it was, and hands over
    // a fresh grant, which replaces the old one.
    {
        let mut svc = WorkspaceService::with_data_dir(data.path()).unwrap();
        let mut asked = Vec::new();
        let info = svc
            .restore_last_workspace_with(&mut |grant| {
                asked.push(grant.to_vec());
                BookmarkResolution::Resolved {
                    root: first.clone(),
                    renewed: Some(b"grant-2".to_vec()),
                }
            })
            .unwrap()
            .unwrap();
        assert_eq!(
            asked,
            vec![b"grant-1".to_vec()],
            "asked about the kept grant"
        );
        assert_eq!(info.id, id);
        assert_eq!(info.moved_from, None);
        svc.close_workspace(&[]).unwrap();
    }
    assert_eq!(kept_grant(data.path()), Some(hex(b"grant-2")));

    // Renamed in Files: the path names nothing, the grant names the folder at
    // its new place, and it opens as the same workspace, saying where it was.
    let was = canonical(&first);
    let second = device.path().join("Notas da casa");
    std::fs::rename(&first, &second).unwrap();
    {
        let mut svc = WorkspaceService::with_data_dir(data.path()).unwrap();
        let info = svc
            .restore_last_workspace_with(&mut |grant| {
                assert_eq!(grant, b"grant-2");
                BookmarkResolution::Resolved {
                    root: second.clone(),
                    renewed: None,
                }
            })
            .unwrap()
            .unwrap();
        assert_eq!(info.id, id, "the same workspace, not a new one");
        assert_eq!(info.root, canonical(&second));
        assert_eq!(info.moved_from.as_deref(), Some(was.as_str()));
        assert_eq!(
            svc.open_note(&rel("hoje.md")).unwrap().note_id,
            note,
            "the note keeps its identity"
        );
        svc.close_workspace(&[]).unwrap();
        let recent = svc.recent_workspaces().unwrap();
        assert_eq!(recent.len(), 1);
        assert_eq!(recent[0].root, canonical(&second));
        assert_eq!(
            recent[0].display_name, "Notas da casa",
            "the remembered name follows the folder"
        );
        assert!(
            recent[0].bookmark.is_none(),
            "the grant does not leave the core"
        );
    }
    assert_eq!(kept_grant(data.path()), Some(hex(b"grant-2")));

    // Gone: the grant names nothing. The entry stays, grant included, and the
    // answer says the folder is out of reach rather than that there is none.
    {
        let mut svc = WorkspaceService::with_data_dir(data.path()).unwrap();
        match svc.restore_last_workspace_with(&mut |_| BookmarkResolution::Unresolvable) {
            Err(CoreError::Unavailable { root, reason }) => {
                assert_eq!(root, canonical(&second));
                assert_eq!(reason, UnavailableReason::PermissionRevoked);
            }
            other => panic!("expected Unavailable, got {other:?}"),
        }
        let recent = svc.recent_workspaces().unwrap();
        assert_eq!(recent.len(), 1, "the entry is kept");
        assert_eq!(recent[0].id, id);
        // And it is the same one when the platform answers again.
        let info = svc
            .reopen_workspace(id, &mut |_| BookmarkResolution::Resolved {
                root: second.clone(),
                renewed: None,
            })
            .unwrap();
        assert_eq!(info.id, id);
        assert_eq!(info.moved_from, None);
        svc.close_workspace(&[]).unwrap();
    }
    assert_eq!(kept_grant(data.path()), Some(hex(b"grant-2")));

    // Opened and not edited, again and again: the folder is byte for byte
    // what the user put there, and nothing was added to it.
    assert_eq!(snapshot(&second), before);
}

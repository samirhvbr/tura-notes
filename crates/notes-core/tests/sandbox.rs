//! A workspace inside the application's own sandbox (iOS) is found again after
//! the sandbox moves.
//!
//! iOS gives every installation a container under a random name and does not
//! promise to keep it: a reinstall, an update or a restore from a backup puts
//! the same `Documents` somewhere else. A registry that remembers the absolute
//! path then names a folder that no longer exists, the welcome screen says the
//! workspace is unreachable, and opening the new path mints a new workspace:
//! the note identities, the session and the drafts kept under the old id are
//! no longer reached, and nothing says so. Seen in the Simulator on 12/10/2026
//! after a reinstall.
//!
//! The data directory sits outside the fake container here. On a device it is
//! inside the container and moves with it, but it is resolved again at every
//! launch, so it is found; the registry's stored roots are the only paths that
//! go stale.

use notes_core::{Session, Tab, WorkspaceService};
use notes_model::{CoreError, RelPath};
use std::path::{Path, PathBuf};

fn rel(s: &str) -> RelPath {
    RelPath::parse(s).unwrap()
}

fn canonical(p: &Path) -> String {
    std::fs::canonicalize(p).unwrap().display().to_string()
}

/// `Containers/Data/Application/<container>/Documents`, the layout iOS uses on
/// a device and in the Simulator.
fn documents(root: &Path, container: &str) -> PathBuf {
    root.join("Containers/Data/Application")
        .join(container)
        .join("Documents")
}

fn reinstall(root: &Path, from: &str, to: &str) {
    let apps = root.join("Containers/Data/Application");
    std::fs::rename(apps.join(from), apps.join(to)).unwrap();
}

#[test]
fn a_sandbox_workspace_keeps_its_identity_when_the_container_moves() {
    let device = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let first = documents(device.path(), "A1B2C3D4-0000-4000-8000-000000000001");
    std::fs::create_dir_all(&first).unwrap();

    // A build from before the sandbox was named: the registry stores the
    // absolute root, as every build up to 1.14.8 did.
    let (id, note) = {
        let mut svc = WorkspaceService::with_data_dir(data.path()).unwrap();
        let info = svc.create_workspace(&first, "notes").unwrap();
        std::fs::write(first.join("notes/today.md"), "# Today\n").unwrap();
        let note = svc.open_note(&rel("today.md")).unwrap().note_id;
        svc.save_session(&Session {
            tabs: vec![Tab {
                note_id: note,
                path: rel("today.md"),
                line: 1,
                col: 3,
                scroll_top: 0,
                pinned: false,
            }],
            active_tab: Some(note),
            ..Session::default()
        })
        .unwrap();
        (info.id, note)
    };

    // Reinstalled: the same Documents, under another container.
    reinstall(
        device.path(),
        "A1B2C3D4-0000-4000-8000-000000000001",
        "E5F6A7B8-0000-4000-8000-000000000002",
    );
    let second = documents(device.path(), "E5F6A7B8-0000-4000-8000-000000000002");
    {
        let mut svc = WorkspaceService::with_data_dir(data.path()).unwrap();
        svc.set_sandbox(&second).unwrap();
        let info = match svc.restore_last_workspace() {
            Ok(Some(info)) => info,
            Ok(None) => panic!("the workspace was forgotten"),
            Err(CoreError::Unavailable { root, .. }) => {
                panic!("the registry still names the old container: {root}")
            }
            Err(e) => panic!("{e:?}"),
        };
        assert_eq!(info.id, id, "the same workspace, not a new one");
        assert_eq!(info.root, canonical(&second.join("notes")));
        assert_eq!(
            svc.open_note(&rel("today.md")).unwrap().note_id,
            note,
            "the note keeps its identity"
        );
        assert_eq!(
            svc.session().unwrap().active_tab,
            Some(note),
            "the session kept under the workspace's id is found"
        );
        let recent = svc.recent_workspaces().unwrap();
        assert_eq!(recent.len(), 1, "no second entry for the same folder");
        assert_eq!(recent[0].root, canonical(&second.join("notes")));
    }

    // Moved again, now with an entry this build wrote: still the same one.
    reinstall(
        device.path(),
        "E5F6A7B8-0000-4000-8000-000000000002",
        "0C0D0E0F-0000-4000-8000-000000000003",
    );
    let third = documents(device.path(), "0C0D0E0F-0000-4000-8000-000000000003");
    let mut svc = WorkspaceService::with_data_dir(data.path()).unwrap();
    svc.set_sandbox(&third).unwrap();
    let info = svc.restore_last_workspace().unwrap().unwrap();
    assert_eq!(info.id, id);
    assert_eq!(info.root, canonical(&third.join("notes")));
}

#[test]
fn a_workspace_outside_the_sandbox_is_left_where_it_is() {
    let device = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let docs = documents(device.path(), "A1B2C3D4-0000-4000-8000-000000000001");
    std::fs::create_dir_all(&docs).unwrap();

    let mut svc = WorkspaceService::with_data_dir(data.path()).unwrap();
    svc.set_sandbox(&docs).unwrap();
    svc.open_workspace(elsewhere.path()).unwrap();
    svc.close_workspace(&[]).unwrap();
    drop(svc);

    let mut svc = WorkspaceService::with_data_dir(data.path()).unwrap();
    svc.set_sandbox(&docs).unwrap();
    let info = svc.restore_last_workspace().unwrap().unwrap();
    assert_eq!(info.root, canonical(elsewhere.path()));
}

use std::path::{Path, PathBuf};

use notes_fs::FileSystem;
use notes_model::{
    portable_name, BaseRev, CoreError, IoKind, NoteId, ReadOnlyReason, RelPath, WorkspaceId,
    RAW_BYTE,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{lock, paths, Open, WorkspaceService};

/// Why a buffer ended up in app data instead of in its note.
///
/// Four causes, not the scope's two: a superset cannot weaken the guarantee, and
/// `stale`/`exit` are the ones that save work nobody asked to lose
/// (`ARCHITECTURE.md` §17.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DraftReason {
    Conflict,
    WriteFailed,
    Stale,
    Exit,
}

/// The schema a draft header is written with, and the highest one this build
/// will read. It was the literal `1` at the single construction site and was
/// read by nobody.
pub const SCHEMA: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DraftInfo {
    pub schema: u32,
    pub note_id: NoteId,
    pub path: RelPath,
    #[ts(type = "number")]
    pub buffer_version: u64,
    pub base_rev: BaseRev,
    pub reason: DraftReason,
    pub written_at: String,
}

/// What recovering the draft of a deleted note produced.
///
/// The copy is published first and the draft removed after it. A removal that
/// fails does not undo a publication that succeeded, so the copy is still the
/// answer; `draft_removed` says whether the draft is gone too.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RecoveredDraft {
    pub path: RelPath,
    /// `false` when the copy exists but the draft could not be removed: it
    /// stays listed, and saving it again would publish a second copy.
    pub draft_removed: bool,
}

/// A draft on disk: one file, one atomic write, bytes preserved exactly.
///
/// Header line of JSON, `\n`, then the buffer verbatim. Two files (`meta.json`
/// plus `buffer`) would need the pair to land atomically, and a half-written
/// pair is precisely the state a draft exists to prevent.
pub struct Draft {
    pub info: DraftInfo,
    pub bytes: Vec<u8>,
}

pub fn path_for(dir: &Path, id: NoteId) -> PathBuf {
    dir.join(format!("{id}.draft"))
}

pub fn write(dir: &Path, draft: &Draft) -> Result<(), CoreError> {
    std::fs::create_dir_all(dir).map_err(|e| CoreError::io("mkdir", dir.display(), &e))?;
    let mut header = serde_json::to_vec(&draft.info).map_err(|e| CoreError::Internal {
        message: format!("draft header: {e}"),
    })?;
    header.push(b'\n');
    header.extend_from_slice(&draft.bytes);
    let mut lock = crate::lock::acquire(&dir.with_extension("lock"))?;
    lock.with(|| crate::state::write_atomic(&path_for(dir, draft.info.note_id), &header))?
}

pub fn read(dir: &Path, id: NoteId) -> Result<Option<Draft>, CoreError> {
    let p = path_for(dir, id);
    let raw = match std::fs::read(&p) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(CoreError::io("read_draft", p.display(), &e)),
    };
    // Unreadable is NOT absent, and answering `Ok(None)` for both is how the
    // file gets destroyed: the caller opens the note as if there were no draft,
    // the user types, the next confirmed save calls `discard`, and `discard`
    // removes the file by path without ever having read it. The only copy of
    // something the user typed is gone, and nothing anywhere said so.
    //
    // Every other state file in this crate goes through `state::load`, which
    // checks the schema before the body, refuses what is ahead and copies aside
    // what is behind. Drafts carry a `schema` field that no code read.
    let unreadable = || CoreError::StateUnreadable {
        store: "draft".into(),
        path: p.display().to_string(),
    };
    let Some(nl) = raw.iter().position(|b| *b == b'\n') else {
        return Err(unreadable());
    };
    // The schema first, so a draft from a newer build is refused as ahead
    // rather than reported as damaged.
    if let Ok(probe) = serde_json::from_slice::<serde_json::Value>(&raw[..nl]) {
        let found = probe.get("schema").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        if found > SCHEMA {
            return Err(CoreError::SchemaAhead {
                store: "draft".into(),
                found,
                supported: SCHEMA,
            });
        }
    }
    let Ok(info) = serde_json::from_slice::<DraftInfo>(&raw[..nl]) else {
        return Err(unreadable());
    };
    Ok(Some(Draft {
        info,
        bytes: raw[nl + 1..].to_vec(),
    }))
}

/// Remove a draft after an explicit resolution.
pub fn discard(dir: &Path, id: NoteId) -> Result<(), CoreError> {
    discard_through(dir, id, u64::MAX)
}

/// Remove a draft only when the confirmed save covers its buffer version.
pub(crate) fn discard_through(dir: &Path, id: NoteId, version: u64) -> Result<(), CoreError> {
    if matches!(
        std::fs::symlink_metadata(path_for(dir, id)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound
    ) {
        return Ok(());
    }
    // Draft writes need to work even when the workspace write lock timed out.
    // Use a separate lock, outside the drafts directory that sync checks.
    let mut lock = crate::lock::acquire(&dir.with_extension("lock"))?;
    lock.with(|| discard_locked(dir, id, version))?
}

fn discard_locked(dir: &Path, id: NoteId, version: u64) -> Result<(), CoreError> {
    let p = path_for(dir, id);
    // Deleting a draft whose header never parsed is deleting bytes nobody has
    // read. `read` now refuses that file rather than calling it absent, so the
    // save that would reach here should not happen — but this is the call that
    // does the destroying, and the cost of being wrong is asymmetric: an
    // unreadable draft is set aside instead, under a name that says why. It is
    // the same choice `conflicts` already makes at the 200 MB mark, where the
    // application says so and deletes nothing.
    match read(dir, id) {
        Ok(None) => return Ok(()),
        Ok(Some(draft)) if draft.info.buffer_version > version => return Ok(()),
        Err(_) if p.exists() => {
            let aside = p.with_extension("draft.unreadable");
            return std::fs::rename(&p, &aside)
                .map_err(|e| CoreError::io("set_aside_draft", aside.display(), &e));
        }
        _ => {}
    }
    match std::fs::remove_file(&p) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(CoreError::io("remove_draft", p.display(), &e)),
    }
}

pub fn list(dir: &Path) -> Vec<DraftInfo> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    rd.flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let id: NoteId = name.strip_suffix(".draft")?.parse().ok()?;
            read(dir, id).ok().flatten().map(|d| d.info)
        })
        .collect()
}

fn original_path<'a>(open: &'a Open, info: &'a DraftInfo) -> &'a RelPath {
    open.registry
        .record(info.note_id)
        .map(|record| &record.path)
        .unwrap_or(&info.path)
}

fn missing(error: &CoreError) -> bool {
    matches!(
        error,
        CoreError::NotFound { .. }
            | CoreError::Io {
                kind: IoKind::NotFound,
                ..
            }
    )
}

impl WorkspaceService {
    /// Pending buffers the usual editor cannot open because the file is gone.
    pub fn missing_note_drafts(&self, workspace: WorkspaceId) -> Result<Vec<DraftInfo>, CoreError> {
        let open = self.open()?;
        if open.id != workspace {
            return Err(CoreError::NoWorkspace);
        }
        open.fs.stat(&RelPath::root())?;
        let mut pending = Vec::new();
        for mut info in self.list_drafts()? {
            let path = original_path(open, &info);
            if open.fs.stat(path).as_ref().is_err_and(missing) {
                info.path = path.clone();
                pending.push(info);
            }
        }
        pending.sort_by(|left, right| left.path.as_str().cmp(right.path.as_str()));
        Ok(pending)
    }

    /// Recover into a new file. Hold the draft lock across publication so a
    /// new buffer cannot replace the snapshot between copying and removing it.
    pub fn recover_missing_note_draft(
        &mut self,
        workspace: WorkspaceId,
        note_id: NoteId,
    ) -> Result<RecoveredDraft, CoreError> {
        let open = self.open()?;
        if open.id != workspace {
            return Err(CoreError::NoWorkspace);
        }
        if open.read_only {
            return Err(CoreError::ReadOnly {
                note_id,
                reason: ReadOnlyReason::Workspace,
            });
        }

        let dir = open.dir.clone();
        let drafts_dir = paths::drafts_dir(&dir);
        let mut workspace_lock = lock::acquire(&paths::lock_file(&dir))?;
        workspace_lock.with(|| {
            self.refresh_entry_registry(&dir)?;
            let mut draft_lock = lock::acquire(&drafts_dir.with_extension("lock"))?;
            draft_lock.with(|| {
                let Some(draft) = read(&drafts_dir, note_id)? else {
                    return Err(CoreError::NotFound {
                        path: note_id.to_string(),
                    });
                };
                let open = self.open()?;
                open.fs.stat(&RelPath::root())?;
                let source = original_path(open, &draft.info);
                match open.fs.stat(source) {
                    Ok(_) => {
                        return Err(CoreError::AlreadyExists {
                            path: source.to_string(),
                        });
                    }
                    Err(error) if missing(&error) => {}
                    Err(error) => return Err(error),
                }
                let parent = source.parent().unwrap_or_else(RelPath::root);
                let base = match open.fs.stat(&parent) {
                    Ok(_) => source.clone(),
                    Err(error) if missing(&error) => RelPath::root().join(source.file_name())?,
                    Err(error) => return Err(error),
                };
                let copy = self.copy_name(&base)?;
                let name = copy.file_name();
                // New names must be portable even if the deleted note was not.
                // Use a fresh basename instead of cutting through a character
                // or a raw-byte escape. Linux limits names to 255 UTF-8 bytes.
                let copy = if name.len() > 255
                    || name.contains(RAW_BYTE)
                    || portable_name(name).is_err()
                {
                    let directory = base.parent().unwrap_or_else(RelPath::root);
                    self.copy_name(&directory.join("Tura Notes.md")?)?
                } else {
                    copy
                };
                open.arm(&copy, notes_fs::hash(&draft.bytes));
                // A failed publication leaves the original draft intact.
                open.fs.create_new(&copy, &draft.bytes)?;
                self.invalidate_paths();
                // From here the copy exists. Failing to remove the draft is
                // reported with the copy, not instead of it: an error here
                // would tell the user the save failed, and a second click
                // would publish a second copy (RV09-04).
                let draft_removed =
                    discard_locked(&drafts_dir, note_id, draft.info.buffer_version).is_ok();
                self.open_mut()?.suspended.remove(&note_id);
                Ok(RecoveredDraft {
                    path: copy,
                    draft_removed,
                })
            })?
        })?
    }
}

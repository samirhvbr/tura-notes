use std::collections::BTreeMap;

use notes_model::{BaseRev, ContentHash, NativeId, NoteId, RelPath, Stat, WorkspaceId};
use serde::{Deserialize, Serialize};

use crate::state::Schemad;

/// One note's identity, as the app knows it. **None of this is ever written into
/// the `.md` file** (`ARCHITECTURE.md` §18.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoteRecord {
    pub path: RelPath,
    pub size: u64,
    pub mtime_ns: i128,
    pub hash: ContentHash,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native_id: Option<NativeId>,
    pub rev: u64,
    pub first_seen: String,
    pub last_seen: String,
}

impl NoteRecord {
    pub fn base_rev(&self) -> BaseRev {
        BaseRev {
            size: self.size,
            mtime_ns: self.mtime_ns,
            hash: self.hash.clone(),
        }
    }
}

/// Per-workspace overrides. `ARCHITECTURE.md` §4.5 says these live in the
/// registry; its schema example omitted the field, which is the whole of gap G6.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WorkspaceSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub autosave_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_hidden: Option<bool>,
    /// Render raw HTML in the preview. Per workspace on purpose: trusting the
    /// notes in one folder says nothing about another (scope §8.4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw_html: Option<bool>,
    /// Fetch remote images. Same reasoning, and the same default: off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote_images: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Registry {
    #[serde(skip)]
    baseline: std::sync::Arc<std::sync::Mutex<Option<Vec<u8>>>>,
    pub schema: u32,
    pub workspace_id: WorkspaceId,
    pub root: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root_native_id: Option<NativeId>,
    pub case_insensitive: bool,
    pub created_at: String,
    #[serde(default)]
    pub settings: WorkspaceSettings,
    pub notes: BTreeMap<NoteId, NoteRecord>,
    /// Reserved for 0.6. Empty before it, and stated so rather than left to be
    /// guessed at.
    #[serde(default)]
    pub tombstones: BTreeMap<String, String>,
}

impl Schemad for Registry {
    const CURRENT: u32 = 1;
    const NAME: &'static str = "registry.json";
    fn baseline(&self) -> Option<Vec<u8>> {
        self.baseline.lock().unwrap().clone()
    }
    fn remember(&self, bytes: &[u8]) {
        *self.baseline.lock().unwrap() = Some(bytes.to_vec());
    }
    fn schema(&self) -> u32 {
        self.schema
    }
}

impl Registry {
    pub fn new(
        workspace_id: WorkspaceId,
        root: &str,
        case_insensitive: bool,
        root_native_id: Option<NativeId>,
    ) -> Self {
        Self {
            baseline: Default::default(),
            schema: Self::CURRENT,
            workspace_id,
            root: root.to_string(),
            root_native_id,
            case_insensitive,
            created_at: crate::now(),
            settings: WorkspaceSettings::default(),
            notes: BTreeMap::new(),
            tombstones: BTreeMap::new(),
        }
    }

    pub fn find_by_path(&self, path: &RelPath) -> Option<(NoteId, &NoteRecord)> {
        self.notes
            .iter()
            .find(|(_, r)| &r.path == path)
            .map(|(id, r)| (*id, r))
    }

    /// Assign or refresh the identity of a note that has just been opened.
    ///
    /// **The registry is populated lazily, when a note is opened — never by
    /// listing** (`docs/DECISIONS-0.1a.md` D-09). Assigning an id at listing
    /// time would mean hashing every file to fill `hash`, and 0.1a has an
    /// acceptance criterion that a 10 000-note workspace lists in under a second
    /// without reading content.
    pub fn observe(&mut self, path: &RelPath, stat: &Stat, hash: ContentHash) -> NoteId {
        let now = crate::now();
        if let Some((id, _)) = self.find_by_path(path) {
            let rec = self.notes.get_mut(&id).expect("just found");
            if rec.hash != hash {
                rec.rev += 1;
            }
            rec.size = stat.size;
            rec.mtime_ns = stat.mtime_ns;
            rec.hash = hash;
            rec.native_id = stat.native_id.clone();
            rec.last_seen = now;
            return id;
        }
        let id = NoteId::new();
        self.notes.insert(
            id,
            NoteRecord {
                path: path.clone(),
                size: stat.size,
                mtime_ns: stat.mtime_ns,
                hash,
                native_id: stat.native_id.clone(),
                rev: 1,
                first_seen: now.clone(),
                last_seen: now,
            },
        );
        id
    }

    pub fn record(&self, id: NoteId) -> Option<&NoteRecord> {
        self.notes.get(&id)
    }

    /// Move every record under `from` to sit under `to`, **keeping its
    /// `NoteId`**.
    ///
    /// This is what makes a rename in the application not reset a tab: scope
    /// §17's 0.1b criterion is *"rename via app não reseta aba/cursor/id"*, and
    /// `ARCHITECTURE.md` §9 says a rename the app performs itself never enters
    /// identity correlation — it updates the registry directly, which is here.
    ///
    /// Renaming a **directory** moves every note beneath it, which is why this
    /// takes a prefix rather than a path: the notes inside a folder the user
    /// renamed did not change, and giving them new ids would lose their history
    /// for a reason invisible to the person who did it.
    ///
    /// Returns the ids that moved.
    pub fn repath(&mut self, from: &RelPath, to: &RelPath) -> Vec<NoteId> {
        let from_s = from.as_str();
        let mut moved = Vec::new();
        for (id, rec) in self.notes.iter_mut() {
            let p = rec.path.as_str();
            let renamed = if p == from_s {
                Some(to.as_str().to_string())
            } else if let Some(rest) = p.strip_prefix(from_s) {
                // Only a real path boundary: `arquivo2/x.md` does not live
                // inside `arquivo/`, and a naive prefix test would move it.
                rest.strip_prefix('/')
                    .map(|rest| format!("{}/{}", to.as_str(), rest))
            } else {
                None
            };
            if let Some(next) = renamed {
                if let Ok(next) = RelPath::parse(&next) {
                    rec.path = next;
                    rec.last_seen = crate::now();
                    moved.push(*id);
                }
            }
        }
        moved
    }

    /// Drop every record at or under `path`. Used by delete, where the file is
    /// gone and the identity has nothing left to name.
    ///
    /// Returns the ids that were dropped, so the UI can close their tabs.
    pub fn forget(&mut self, path: &RelPath) -> Vec<NoteId> {
        let p = path.as_str();
        let gone: Vec<NoteId> = self
            .notes
            .iter()
            .filter(|(_, r)| {
                let q = r.path.as_str();
                q == p || q.strip_prefix(p).is_some_and(|rest| rest.starts_with('/'))
            })
            .map(|(id, _)| *id)
            .collect();
        for id in &gone {
            self.notes.remove(id);
        }
        gone
    }
}

/// The global index. `last_workspace` is an addition to `ARCHITECTURE.md` §4's
/// shape: "persistir o último workspace" is 0.1a scope, and neither the
/// per-workspace directory nor a list of recents answers *which one was last*
/// without inventing a tie-break (`docs/DECISIONS-0.1a.md` D-10).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspacesIndex {
    pub schema: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_workspace: Option<WorkspaceId>,
    #[serde(default)]
    pub workspaces: Vec<WorkspaceEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct WorkspaceEntry {
    pub id: WorkspaceId,
    /// The canonical root at the time of registration. A moved folder is not
    /// found by this and is offered for reconnection rather than adopted
    /// silently (scope §6.2).
    pub root: String,
    pub display_name: String,
    pub last_opened: String,
    /// For a workspace inside the application's own sandbox (iOS), its root
    /// relative to the sandbox's `Documents` folder: `/`-separated, and empty
    /// for `Documents` itself. iOS moves the container across reinstalls,
    /// updates and restores, so `root` is recomputed from this at every read of
    /// the index and is only the last place the folder was seen. `None` for a
    /// folder anywhere else, which is found by `root` as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(skip)]
    pub sandbox: Option<String>,
    /// The platform's grant to reach this folder again, for a folder outside
    /// the application that the user picked (an iOS security-scoped bookmark),
    /// hex-encoded. The grant names the folder when its path no longer does:
    /// reopening asks the platform first ([`crate::BookmarkResolution`]). Kept
    /// here, in the application's own data, never in the folder or in `.notes/`
    /// (ADR-001, ADR-004, ADR-115). `None` for a folder opened by its path, and
    /// for one inside the sandbox, which `sandbox` finds instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(skip)]
    pub bookmark: Option<String>,
}

/// A platform grant as it is kept in the index: lowercase hex, two characters
/// per byte. A grant is opaque bytes, and JSON has no other way to hold them.
pub(crate) fn encode_grant(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The bytes of a grant kept by [`encode_grant`]; `None` for anything else.
pub(crate) fn decode_grant(hex: &str) -> Option<Vec<u8>> {
    if !hex.len().is_multiple_of(2) {
        return None;
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok())
        .collect()
}

impl Schemad for WorkspacesIndex {
    const CURRENT: u32 = 1;
    const NAME: &'static str = "workspaces.json";
    fn schema(&self) -> u32 {
        self.schema
    }
}

impl Default for WorkspacesIndex {
    fn default() -> Self {
        Self {
            schema: Self::CURRENT,
            last_workspace: None,
            workspaces: Vec::new(),
        }
    }
}

impl WorkspacesIndex {
    pub fn by_root(&self, root: &str) -> Option<&WorkspaceEntry> {
        self.workspaces.iter().find(|w| w.root == root)
    }

    pub fn touch(
        &mut self,
        id: WorkspaceId,
        root: &str,
        display_name: &str,
        sandbox: Option<String>,
    ) {
        let now = crate::now();
        match self.workspaces.iter_mut().find(|w| w.id == id) {
            Some(w) => {
                w.root = root.to_string();
                w.last_opened = now;
                w.sandbox = sandbox;
            }
            None => self.workspaces.push(WorkspaceEntry {
                id,
                root: root.to_string(),
                display_name: display_name.to_string(),
                last_opened: now,
                sandbox,
                bookmark: None,
            }),
        }
        self.last_workspace = Some(id);
    }

    /// Re-anchor every sandbox workspace to the container this process runs in.
    ///
    /// An entry that already knows its place inside the sandbox gets its root
    /// from it. An entry written before the sandbox was named (up to 1.14.8)
    /// knows only an absolute root; when that root is the `Documents` of a
    /// container next to this one, it is the same folder under another
    /// container name, and it is adopted as such. Nothing is written here: the
    /// next store of the index persists what this computed.
    pub fn rebase_sandbox(&mut self, documents: &std::path::Path) {
        for entry in &mut self.workspaces {
            let place = entry
                .sandbox
                .clone()
                .or_else(|| sandbox_place(std::path::Path::new(&entry.root), documents));
            if let Some(place) = place {
                let mut root = documents.to_path_buf();
                if !place.is_empty() {
                    root.push(&place);
                }
                entry.root = root.display().to_string();
                entry.sandbox = Some(place);
            }
        }
    }
}

/// Where `root` lies inside the sandbox whose `Documents` is `documents`, also
/// when `root` was recorded under an earlier container of the same application.
///
/// iOS keeps an application's containers side by side, `…/Application/<name>/`,
/// and only `<name>` changes. So a root counts as inside the sandbox when it is
/// under `documents`, or under `Documents` of a sibling container; any other
/// folder answers `None` and is left alone.
pub fn sandbox_place(root: &std::path::Path, documents: &std::path::Path) -> Option<String> {
    use std::path::Component;
    let inside = match root.strip_prefix(documents) {
        Ok(rest) => rest.to_path_buf(),
        Err(_) => {
            let containers = documents.parent()?.parent()?;
            let mut rest = root.strip_prefix(containers).ok()?.components();
            let (Some(Component::Normal(_)), Some(Component::Normal(folder))) =
                (rest.next(), rest.next())
            else {
                return None;
            };
            if Some(folder) != documents.file_name() {
                return None;
            }
            rest.as_path().to_path_buf()
        }
    };
    let mut parts = Vec::new();
    for part in inside.components() {
        match part {
            Component::Normal(name) => parts.push(name.to_str()?.to_string()),
            _ => return None,
        }
    }
    Some(parts.join("/"))
}

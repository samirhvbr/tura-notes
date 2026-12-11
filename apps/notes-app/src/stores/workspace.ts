import { create } from "zustand";
import { askConfirm, askText } from "../app/dialog";
import { t as tr } from "../i18n";
import * as ipc from "../ipc";
import { acquireSyncBarrier, endSyncBarrier, isComposing, isSyncBarrierBusy } from "../ipc/barrier";
import type { CoreError, Entry, NoteId, RelPath, WorkspaceId, WorkspaceInfo } from "../ipc";
import { useEditor } from "./editor";
import { dirty as remoteDirty, useRemoteDoc } from "./remoteDoc";
import { useTabs } from "./tabs";

/** Directories always come first; this orders what follows within each kind. */
export type SortMode = "name" | "name-desc";

interface WorkspaceState {
  info: WorkspaceInfo | null;
  /** Directory listings, keyed by path. The tree is lazy: a directory is
   *  listed when it is first expanded, never up front. */
  listings: Record<string, Entry[]>;
  expanded: Set<string>;
  error: CoreError | null;
  /**
   * How the explorer orders a directory.
   *
   * The **core's** order is directories first, then names case-insensitively,
   * and it is stable so the tree does not reshuffle between listings
   * (`LocalFs::list`). That stays the default and the sort here reorders what
   * came back — it never asks the core for a different order, because the order
   * a directory listing arrives in is a filesystem question and the order a
   * person wants to read it in is not.
   */
  sort: SortMode;

  restore: () => Promise<void>;
  adopt: (info: WorkspaceInfo) => Promise<void>;
  /**
   * Put the current workspace down. `true` when it is down.
   *
   * `false` means the user was asked about unsaved work and said no — which is
   * an answer, not a failure, and the caller must not carry on as though the
   * workspace had closed.
   */
  leave: () => Promise<boolean>;
  /** Leave, then open `root`. In that order, so the guard is on the path. */
  switchTo: (root: string) => Promise<void>;
  /** iOS: the system folder picker, then the switch (ADR-115). */
  switchToPicked: () => Promise<void>;
  /** A remembered workspace, by id, through its kept grant (ADR-115). */
  reopen: (id: WorkspaceId) => Promise<void>;
  /** Ask for a name, leave, then create a workspace under `parent`. */
  createIn: (parent: string) => Promise<void>;
  list: (dir: RelPath) => Promise<void>;
  toggle: (dir: RelPath) => Promise<void>;
  /** Expand every folder on the way to `path`, so the tree can show it. */
  reveal: (path: RelPath) => Promise<void>;
  refresh: (dir: RelPath) => Promise<void>;
  setSort: (s: SortMode) => void;
  /** Fold every expanded directory. The listings are kept — they are cheap and
   *  still correct; only the expansion state changes. */
  collapseAll: () => void;
  fail: (e: unknown) => void;
  /** A short, non-error message — "moved to the trash", "duplicated as …".
   *  Scope §7.7 requires the application to *say* which of two things it did,
   *  and an error banner is the wrong shape for something that went right. */
  notice: string | null;
  /** The folder a workspace was found in after a rename or a move (ADR-115).
   *  Kept as data and worded where it is drawn: the workspace is restored
   *  before the settings load, and a sentence made then would be in the
   *  system's language rather than the one the user chose. */
  moved: { from: string; to: string } | null;
  note: (message: string) => void;
  clearNote: () => void;
}

/** The part of two folder paths that differs: two names after a rename, the
 *  folders that changed after a move, never the device's whole storage path. */
export function movedPaths(from: string, to: string): { from: string; to: string } {
  const a = from.split("/");
  const b = to.split("/");
  let i = 0;
  while (i < a.length - 1 && i < b.length - 1 && a[i] === b[i]) i++;
  return { from: a.slice(i).join("/"), to: b.slice(i).join("/") };
}

export const useWorkspace = create<WorkspaceState>((set, get) => ({
  info: null,
  listings: {},
  expanded: new Set(),
  error: null,
  sort: "name",

  notice: null,
  moved: null,

  setSort: (sort) => set({ sort }),
  collapseAll: () => set({ expanded: new Set() }),

  fail: (e) => set({ error: ipc.asCoreError(e) }),
  note: (notice) => set({ notice }),
  clearNote: () => set({ notice: null, moved: null }),

  async restore() {
    try {
      const info = await ipc.workspaceRestoreLast();
      if (info) await get().adopt(info);
    } catch (e) {
      // A workspace that moved is reported, not silently forgotten: "no
      // workspace" and "your notes are not where they were" are different.
      get().fail(e);
    }
  },

  async adopt(info) {
    // Renamed or moved since it was last open, and found by its grant
    // (ADR-115): the same workspace, and the user is told where it went.
    const moved = info.moved_from ? movedPaths(info.moved_from, info.root) : null;
    set({ info, listings: {}, expanded: new Set(), error: null, moved });
    await get().list(ipc.ROOT);
  },

  async leave() {
    const close = async () => {
      let held = false;
      try {
        held = await acquireSyncBarrier();
        if (!held || isComposing()) throw { code: "sync", cause: "busy" } as CoreError;
        // A keystroke or an IPC response can change the buffer during the
        // drain. Only this frozen dirty list authorizes the native close.
        await ipc.workspaceClose(dirtyNotes());
        // Keep input frozen until nothing can point into the closed workspace.
        useEditor.getState().close();
        useTabs.getState().reset();
        set({ info: null, listings: {}, expanded: new Set(), error: null, notice: null, moved: null });
      } finally {
        if (held) endSyncBarrier();
        // A debounce can expire during the claim as well as under the lock.
        // Resume after a timeout too, once no other flow owns the barrier.
        if (!isSyncBarrierBusy()) {
          const local = useEditor.getState();
          if (local.doc && local.doc.bufferVersion !== local.doc.savedVersion) {
            void (local.doc.conflict ? local.keepDraft("conflict") : local.save());
          }
          const remote = useRemoteDoc.getState();
          if (remoteDirty(remote.doc)) void remote.save();
        }
      }
    };
    try {
      await close();
    } catch (e) {
      const err = ipc.asCoreError(e);
      if (err.code !== "dirty_buffers") {
        get().fail(e);
        return false;
      }
      // Named, so the question can be about *this* note rather than about
      // "unsaved changes" in the abstract. Never `window.confirm`: it does
      // nothing in a WebView and takes the flow behind it with it.
      const doc = useEditor.getState().doc;
      const ok = await askConfirm({
        title: tr("workspace.dirtyTitle"),
        body: tr("workspace.dirtyBody", { name: doc?.path ?? "" }),
        confirmLabel: tr("workspace.dirtySave"),
      });
      if (!ok) return false;
      await useEditor.getState().save(true);
      try {
        await close();
      } catch (again) {
        // The save did not take — a full disk, a permission, a conflict. The
        // workspace stays open, which is the only answer that keeps the buffer.
        get().fail(again);
        return false;
      }
    }
    return true;
  },

  async switchTo(root) {
    if (!(await get().leave())) return;
    try {
      await get().adopt(await ipc.workspaceOpen(root));
    } catch (e) {
      // Left, and could not arrive. Welcome is the honest place to be, and the
      // error says why the folder did not open.
      get().fail(e);
    }
  },

  async switchToPicked() {
    // Picked before anything is left, so a cancel changes nothing. Only a
    // folder actually picked closes the current workspace, through the same
    // guard as every other switch.
    let picked: string | null;
    try {
      picked = await ipc.workspacePickFolder();
    } catch (e) {
      get().fail(e);
      return;
    }
    if (!picked) return;
    if (!(await get().leave())) {
      void ipc.workspacePickDiscard().catch(() => undefined);
      return;
    }
    try {
      await get().adopt(await ipc.workspaceOpenPicked(picked));
    } catch (e) {
      get().fail(e);
    }
  },

  async reopen(id) {
    if (!(await get().leave())) return;
    try {
      await get().adopt(await ipc.workspaceReopen(id));
    } catch (e) {
      get().fail(e);
    }
  },

  async createIn(parent) {
    const name = await askText({
      title: tr("welcome.create"),
      label: tr("welcome.createName"),
      initial: "notes",
      confirmLabel: tr("dialog.create"),
      validate: (v) => (v.trim() ? null : tr("dialog.nameRequired")),
    });
    if (!name) return;
    if (!(await get().leave())) return;
    try {
      await get().adopt(await ipc.workspaceCreate(parent, name));
    } catch (e) {
      get().fail(e);
    }
  },

  async list(dir) {
    try {
      const entries = await ipc.treeList(dir);
      set((s) => ({ listings: { ...s.listings, [dir]: entries } }));
    } catch (e) {
      get().fail(e);
    }
  },

  async toggle(dir) {
    const expanded = new Set(get().expanded);
    if (expanded.has(dir)) {
      expanded.delete(dir);
      set({ expanded });
      return;
    }
    expanded.add(dir);
    set({ expanded });
    if (!get().listings[dir]) await get().list(dir);
  },

  /**
   * Open the folders between the root and `path`.
   *
   * A note inside a folder was invisible in the tree until somebody expanded
   * its way there by hand — which on a restart meant the editor had the note,
   * the tab strip had the note, and the one panel whose job is to say *where a
   * note lives* showed a collapsed folder. Reported as opening "sem foco no
   * arquivo aberto", and the missing part is the location rather than the
   * focus: the row already draws itself selected once it exists.
   *
   * Each level is listed before the next is expanded, because a directory is
   * only listed when it is first opened and the child's listing is what proves
   * the next level exists. One `tree_list` per level, no content read.
   */
  async reveal(path) {
    const parts = path.split("/").slice(0, -1);
    if (!parts.length) return;
    let dir = "" as RelPath;
    for (const part of parts) {
      dir = (dir ? `${dir}/${part}` : part) as RelPath;
      if (!get().listings[dir]) await get().list(dir);
      if (!get().listings[dir]) return; // the folder is gone; stop rather than guess
      set((s) => ({ expanded: new Set(s.expanded).add(dir) }));
    }
  },

  async refresh(dir) {
    await get().list(dir);
  },
}));

/**
 * The notes the core has to be told about before it will close.
 *
 * The same rule `stores/sync.ts` applies for reconciliation, and for the same
 * reason: the buffers live here and the core cannot see them
 * (`ARCHITECTURE.md` §5).
 */
function dirtyNotes(): NoteId[] {
  const doc = useEditor.getState().doc;
  return doc && doc.bufferVersion !== doc.savedVersion ? [doc.noteId] : [];
}

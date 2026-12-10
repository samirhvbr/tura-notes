import { useEffect, useState } from "react";
import { t } from "../i18n";
import * as ipc from "../ipc";
import { useEditor } from "../stores/editor";
import { useWorkspace } from "../stores/workspace";

export function MissingNoteDrafts({ workspace }: { workspace: ipc.WorkspaceInfo }) {
  const activeNote = useEditor((s) => s.doc?.noteId);
  const activeDraft = useEditor((s) => s.doc?.draft?.note_id);
  const [drafts, setDrafts] = useState<ipc.DraftInfo[]>([]);
  const [busy, setBusy] = useState(false);
  const [revision, setRevision] = useState(0);

  useEffect(() => {
    let live = true;
    void ipc.draftListMissingNotes(workspace.id).then((next) => {
      if (live && useWorkspace.getState().info === workspace) setDrafts(next);
    }).catch((error) => {
      if (live && useWorkspace.getState().info === workspace) useWorkspace.getState().fail(error);
    });
    return () => { live = false; };
  }, [workspace, activeDraft, revision]);

  const saveCopy = async (noteId: ipc.NoteId) => {
    if (busy || useWorkspace.getState().info !== workspace ||
        useEditor.getState().doc?.noteId === noteId) return;
    setBusy(true);
    try {
      const { path: copy, draft_removed } = await ipc.draftRecoverMissingNote(workspace.id, noteId);
      if (useWorkspace.getState().info !== workspace) return;
      // The copy exists either way. A draft that could not be removed is still
      // listed, and saving it again would publish a second copy, so say so.
      if (draft_removed) setDrafts((current) => current.filter((draft) => draft.note_id !== noteId));
      const parent = copy.includes("/") ? copy.slice(0, copy.lastIndexOf("/")) as ipc.RelPath : ipc.ROOT;
      const { note, refresh } = useWorkspace.getState();
      note(t(draft_removed ? "draft.missing.saved" : "draft.missing.savedKept", { path: copy }));
      await refresh(parent);
    } catch (error) {
      if (useWorkspace.getState().info === workspace) useWorkspace.getState().fail(error);
    } finally {
      if (useWorkspace.getState().info === workspace) {
        setBusy(false);
        setRevision((value) => value + 1);
      }
    }
  };

  // The existing conflict editor owns the live buffer for the active note.
  const missing = drafts.filter((draft) => draft.note_id !== activeNote);
  if (!missing.length) return null;
  return (
    <details className="banner warn missing-drafts">
      <summary>{t("draft.missing.title", { count: missing.length })}</summary>
      {workspace.read_only && <p>{t("draft.missing.readOnly")}</p>}
      <ul>
        {missing.map((draft) => (
          <li key={draft.note_id}>
            <span>{draft.path}</span>
            <button type="button" disabled={busy || !!workspace.read_only}
              aria-label={t("draft.missing.copyLabel", { path: draft.path })}
              onClick={() => void saveCopy(draft.note_id)}
            >
              {t("draft.missing.copy")}
            </button>
          </li>
        ))}
      </ul>
    </details>
  );
}

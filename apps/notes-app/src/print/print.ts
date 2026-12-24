import { create } from "zustand";
import * as ipc from "../ipc";
import { useEditor } from "../stores/editor";
import { useRemoteDoc } from "../stores/remoteDoc";
import { useUi } from "../stores/ui";

/**
 * Printing the note on screen (ADR-116).
 *
 * What goes to paper is the note as the preview draws it, from the text the
 * editor holds: nothing is saved, flushed or written for it. The HTML comes from
 * the same two commands as the preview (`markdown_render`, `remote_render`), so
 * a remote image the preview blocks is not fetched by printing either.
 *
 * This store holds the one note being printed; `PrintSheet` draws it and opens
 * the dialog.
 */
export interface PrintJob {
  /** The file name without its extension: the name the dialog offers for a PDF. */
  title: string;
  /** From a Rust render command, and from nowhere else (see `RenderedHtml`). */
  html: string;
}

interface PrintState {
  job: PrintJob | null;
  /** From the click until the dialog has opened, so a second click is not a
   *  second dialog. */
  busy: boolean;
  error: ipc.CoreError | null;
  opened: () => void;
  finish: () => void;
  fail: (error: unknown) => void;
}

export const usePrint = create<PrintState>((set) => ({
  job: null,
  busy: false,
  error: null,
  opened: () => set({ busy: false }),
  finish: () => set({ job: null, busy: false }),
  fail: (error) => set({ job: null, busy: false, error: error ? ipc.asCoreError(error) : null }),
}));

/**
 * Which store holds the note the person is looking at. With a remote note open
 * the local one is still in its own store, hidden, and with the graph open
 * neither is on screen; a command that asks only one of the stores acts on a
 * note nobody is seeing.
 */
function onScreen({ panel, mainView }: Pick<ReturnType<typeof useUi.getState>, "panel" | "mainView">) {
  return panel === "graph" ? null : mainView;
}

/** Whether there is a note on screen to print. */
export function useNoteOnScreen(): boolean {
  const where = useUi(onScreen);
  const local = useEditor((s) => !!s.doc);
  const remote = useRemoteDoc((s) => !!s.doc);
  return where === "remote" ? remote : where === "local" && local;
}

export async function printNote(): Promise<void> {
  const where = onScreen(useUi.getState());
  const note =
    where === "remote" ? useRemoteDoc.getState().doc : where === "local" ? useEditor.getState().doc : null;
  if (!note || usePrint.getState().busy) return;
  usePrint.setState({ busy: true, error: null });
  try {
    const render = where === "remote" ? ipc.remoteRender : ipc.markdownRender;
    const { html } = await render(note.path, note.text);
    const name = note.path.split("/").pop() ?? note.path;
    usePrint.setState({ job: { title: name.replace(/\.(md|markdown|mdown|mkd)$/i, ""), html } });
  } catch (error) {
    usePrint.getState().fail(error);
  }
}

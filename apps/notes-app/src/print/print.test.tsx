// @vitest-environment jsdom
import "@testing-library/jest-dom/vitest";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { cleanup, render, waitFor } from "@testing-library/react";
vi.mock("../ipc", async (original) => ({
  ...(await original<typeof import("../ipc")>()),
  markdownRender: vi.fn(async (_path: string, text: string) => rendered(`local: ${text}`)),
  remoteRender: vi.fn(async (_path: string, text: string) => rendered(`remote: ${text}`)),
  pagePrint: vi.fn(async () => true),
  noteSave: vi.fn(),
  noteFlush: vi.fn(),
  draftWrite: vi.fn(),
}));
const rendered = (html: string) => ({ html, outline: [], blocked_remote: [], shown_remote: [] });
const ipc = await import("../ipc");
const { PrintSheet } = await import("./PrintSheet");
const { printNote, usePrint } = await import("./print");
const { fitTables } = await import("./tables");
const { useEditor } = await import("../stores/editor");
const { useRemoteDoc } = await import("../stores/remoteDoc");
const { useUi } = await import("../stores/ui");

type LocalDoc = NonNullable<ReturnType<typeof useEditor.getState>["doc"]>;
type RemoteDoc = NonNullable<ReturnType<typeof useRemoteDoc.getState>["doc"]>;

/** What was on the sheet at the moment the dialog was asked for. */
let paper: string | undefined;
const sheet = () => document.querySelector(".print-sheet")?.textContent ?? undefined;

beforeEach(() => {
  paper = undefined;
  vi.mocked(ipc.pagePrint).mockImplementation(async () => {
    paper = sheet();
    return true;
  });
  useEditor.setState({ doc: { path: "a/local.md", text: "typed, not saved", status: "pending" } as LocalDoc });
  useRemoteDoc.setState({ doc: { path: "b/remote.md", text: "server's" } as RemoteDoc });
  useUi.setState({ mainView: "local", panel: "files" });
  render(<PrintSheet />);
});
afterEach(() => {
  cleanup();
  usePrint.setState({ job: null, busy: false, error: null });
  useEditor.setState({ doc: null });
  useRemoteDoc.setState({ doc: null });
  vi.clearAllMocks();
});

it("prints the text in the editor, unsaved included, and writes nothing", async () => {
  await printNote();
  await waitFor(() => expect(paper).toBe("local: typed, not saved"));
  expect(document.title).toBe("local");
  for (const write of [ipc.noteSave, ipc.noteFlush, ipc.draftWrite]) expect(write).not.toHaveBeenCalled();
});

it("prints the remote note when that is the one on screen, not the local one behind it", async () => {
  useUi.setState({ mainView: "remote" });
  await printNote();
  await waitFor(() => expect(paper).toBe("remote: server's"));
  expect(ipc.markdownRender).not.toHaveBeenCalled();
});

it("prints nothing while the graph covers the note", async () => {
  useUi.setState({ panel: "graph" });
  await printNote();
  expect(usePrint.getState().job).toBeNull();
  expect(ipc.pagePrint).not.toHaveBeenCalled();
});

it("takes the sheet away after printing, and prints again", async () => {
  await printNote();
  await waitFor(() => expect(usePrint.getState().busy).toBe(false));
  window.dispatchEvent(new Event("afterprint"));
  await waitFor(() => expect(sheet()).toBeUndefined());
  await printNote();
  await waitFor(() => expect(ipc.pagePrint).toHaveBeenCalledTimes(2));
});

it("asks the page to print where the shell leaves it to the page (Linux, Windows)", async () => {
  vi.mocked(ipc.pagePrint).mockResolvedValue(false);
  const page = vi.spyOn(window, "print").mockImplementation(() => {});
  await printNote();
  await waitFor(() => expect(page).toHaveBeenCalledOnce());
});

it("says so when the dialog could not open, and leaves the button usable", async () => {
  vi.mocked(ipc.pagePrint).mockRejectedValue({ code: "internal", message: "no dialog" });
  await printNote();
  await waitFor(() => expect(document.querySelector('[role="alert"]')).toBeInTheDocument());
  expect(usePrint.getState().busy).toBe(false);
  expect(sheet()).toBeUndefined();
});

it("shrinks a table only when its columns' own words do not fit the sheet", () => {
  const table = (cells: string[]) => {
    const host = document.createElement("div");
    host.innerHTML = `<table><tr>${cells.map((c) => `<td>${c}</td>`).join("")}</tr></table>`;
    fitTables(host);
    return host.querySelector("table")!;
  };
  // A long sentence wraps; the short column beside it keeps room for its word.
  const prose = table(["Pendente", "uma frase longa ".repeat(40)]);
  expect(prose.style.fontSize).toBe("11pt");
  expect(prose.rows[0]!.cells[0]!.style.minWidth).toBe("10ch");
  expect(parseFloat(table(Array(9).fill("palavra00")).style.fontSize)).toBeLessThan(11);
  // Past the smallest legible type, words break instead of columns being cut.
  const huge = table(Array(30).fill("palavra00"));
  expect(huge.style.fontSize).toBe("6.5pt");
  expect(huge.rows[0]!.cells[0]!.style.minWidth).toBe("");
});

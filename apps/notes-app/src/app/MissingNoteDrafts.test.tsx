// @vitest-environment jsdom
import "@testing-library/jest-dom/vitest";
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import * as ipc from "../ipc";
import { useWorkspace } from "../stores/workspace";
import { MissingNoteDrafts } from "./MissingNoteDrafts";

vi.mock("../ipc", async (original) => ({
  ...(await original<typeof import("../ipc")>()),
  draftListMissingNotes: vi.fn(),
  draftRecoverMissingNote: vi.fn(),
  treeList: vi.fn(),
}));

const workspace: ipc.WorkspaceInfo = {
  id: "workspace",
  root: "/example",
  display_name: "Example",
  caps: {
    atomic_replace: true, rename: true, trash: true, watch: true, native_id: true,
    preserve_mode: true, create_new: true, same_volume_move: true,
  },
  read_only: null,
  case_insensitive: false,
  restored: true,
};
const draft: ipc.DraftInfo = {
  schema: 1, note_id: "deleted-note", path: "folder/notes.md", buffer_version: 2,
  base_rev: { hash: "hash", size: 1, mtime_ns: "1000" },
  reason: "conflict", written_at: "2026-12-02T00:00:00Z",
};

beforeEach(() => {
  vi.resetAllMocks();
  useWorkspace.setState({ info: workspace, listings: {}, notice: null, error: null });
  vi.mocked(ipc.draftListMissingNotes).mockResolvedValue([draft]);
  vi.mocked(ipc.treeList).mockResolvedValue([]);
});
afterEach(cleanup);

async function openRecovery() {
  render(<MissingNoteDrafts workspace={workspace} />);
  fireEvent.click(await screen.findByText("Drafts for missing files (1)"));
  return screen.getByRole("button", { name: "Save the draft of folder/notes.md as a copy" });
}

it("offers the missing file's draft without an open tab and reports the new copy", async () => {
  vi.mocked(ipc.draftListMissingNotes).mockResolvedValueOnce([draft]).mockResolvedValue([]);
  vi.mocked(ipc.draftRecoverMissingNote).mockResolvedValue({ path: "folder/notes (local).md", draft_removed: true });

  fireEvent.click(await openRecovery());
  await waitFor(() => expect(useWorkspace.getState().notice).toBe("Draft recovered as folder/notes (local).md."));
  expect(ipc.draftRecoverMissingNote).toHaveBeenCalledWith(workspace.id, draft.note_id);
  expect(ipc.treeList).toHaveBeenCalledWith("folder");
  expect(screen.queryByText("Drafts for missing files (1)")).not.toBeInTheDocument();
});

it("reports the copy and keeps the draft listed when the draft could not be removed", async () => {
  vi.mocked(ipc.draftRecoverMissingNote).mockResolvedValue({ path: "folder/notes (local).md", draft_removed: false });

  fireEvent.click(await openRecovery());
  await waitFor(() => expect(useWorkspace.getState().notice).toBe(
    "Draft recovered as folder/notes (local).md, but the draft could not be removed from this device. " +
    "It is still listed: saving it again would make a second copy.",
  ));
  expect(useWorkspace.getState().error).toBeNull();
  expect(ipc.treeList).toHaveBeenCalledWith("folder");
  expect(screen.getByText("Drafts for missing files (1)")).toBeInTheDocument();
});

it("keeps the action available if publishing the copy fails", async () => {
  const failure = { code: "io", op: "create_temp", path: "folder/notes (local).md", kind: "disk_full" } as const;
  vi.mocked(ipc.draftRecoverMissingNote).mockRejectedValue(failure);

  const save = await openRecovery();
  fireEvent.click(save);
  await waitFor(() => expect(useWorkspace.getState().error).toBe(failure));
  expect(useWorkspace.getState().notice).toBeNull();
  expect(save).toBeEnabled();
});

it("does not refresh a different workspace when the recovery reply is delayed", async () => {
  let finish!: (recovered: ipc.RecoveredDraft) => void;
  vi.mocked(ipc.draftRecoverMissingNote).mockReturnValue(new Promise((resolve) => { finish = resolve; }));
  fireEvent.click(await openRecovery());

  await act(async () => {
    useWorkspace.setState({ info: { ...workspace, id: "new-workspace", root: "/different" } });
    finish({ path: "folder/notes (local).md", draft_removed: true });
  });

  expect(useWorkspace.getState().notice).toBeNull();
  expect(ipc.treeList).not.toHaveBeenCalled();
});

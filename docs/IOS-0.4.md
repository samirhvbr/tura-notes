# The iOS folder: picker, grant and reopening

> **Status:** `PROPOSED` · Milestone 0.4 · **Built in 1.14.13 and run in the iOS
> Simulator, never on a device.** It follows the rule of
> [MOBILE-0.4.md](MOBILE-0.4.md): a mobile adapter's page moves to `ACTIVE`
> when the adapter exists **and a device has run it**, so this one stays
> `PROPOSED` until an iPhone has. The decision is
> [ADR-115](decisions.md#adr-115--an-ios-folder-is-granted-by-the-system-picker-the-core-keeps-the-bookmark-and-decides-what-it-means);
> the owner checks live in [ACCEPTANCE-0.4.md](ACCEPTANCE-0.4.md), and none is
> ticked by anything below.

[ADR-008](decisions.md#adr-008--desktop-first-mobile-at-milestone-04-behind-the-same-abstraction)
said that "a folder the user chose" is a desktop concept and that iOS has no
equivalent. This page is the equivalent, as built: how a folder outside the
application's sandbox becomes a workspace, what is remembered so it opens
again, and what the application does when the folder moved or can no longer be
reached.

## What the user does

- **Open Folder** shows the system picker (`UIDocumentPickerViewController`,
  folders only). Cancelling it changes nothing: the workspace that was open
  stays open. Picking a folder opens it; from the workspace menu, the open
  workspace is left only after a folder was picked, through the same
  unsaved-text guard as every switch.
- **Create Workspace** still makes the folder inside the application's own
  `Documents`, visible in Files under On My iPhone ▸ Tura Notes.
- **A remembered folder** in the welcome list or the workspace menu opens by its
  id, not by its path: the path alone opens nothing on iOS after a restart.

## What is remembered, and where

The grant is a **security-scoped bookmark**: opaque bytes the system resolves
back into the folder, also after it was renamed or moved. It is kept in the
application's own data, in the workspace index (`workspaces.json`, field
`bookmark` of the entry, hex). **It is never written into the folder or into
`.notes/`**, so nothing lands among the user's notes, and a note opened and not
edited stays byte-identical
([ADR-001](decisions.md#adr-001--markdown-files-on-the-filesystem-are-the-source-of-truth),
[ADR-004](decisions.md#adr-004--notes-holds-only-data-that-can-be-rebuilt-and-must-be-deletable)).
The page never receives it: `recent_workspaces` strips it.

A folder picked **inside** the sandbox keeps no grant; its place relative to
`Documents` finds it again after the container moves (1.14.9).

## What happens when a remembered folder opens

The shell asks the platform to resolve the grant; `notes-core` decides what the
answer means (`BookmarkResolution`), and that decision is tested without a
device in `crates/notes-core/tests/granted_folder.rs`:

| The platform answers | The application |
|---|---|
| the folder, where it was | opens it; a renewed grant, if the system made one because the old was stale, replaces the old in the index |
| the folder, somewhere else (renamed or moved) | moves the entry to the new place **before** opening, so it is the **same** workspace — note identities, drafts, session and tabs — and the entry takes the folder's new name; a banner says where it was and where it is now, once |
| nothing | refuses with "not reachable", **keeps the entry and its grant**, and asks the user to choose the folder again with Open Folder; nothing is forgotten because a provider was offline for a moment |

Choosing the folder again **at the same place** keeps the same workspace and
replaces the grant. Choosing it from somewhere else makes a new workspace,
because nothing ties the folder to the old entry once its grant names nothing
(see what remains).

The same rules run at start-up for the last workspace, and when an entry is
opened from a list.

## How long access is held

`startAccessingSecurityScopedResource` is balanced by one stop, and only a start
that answered `true` is stopped:

- the open workspace's access is held until it closes or another opens;
- an open that fails lets go of the access it started;
- a folder picked and not opened (the switch was refused, say) is discarded,
  and its access with it.

## Commands

| Command | Does |
|---|---|
| `workspace_pick_folder()` | shows the picker; `null` on cancel, otherwise the picked folder's path, kept with its grant in the shell |
| `workspace_open_picked(root)` | opens the folder just picked and stores its grant in the index |
| `workspace_pick_discard()` | forgets a picked folder that will not be opened |
| `workspace_reopen(id)` | opens a remembered workspace through its grant, by the rules above |

`workspace_pick_folder` is `async`: a synchronous Tauri command runs on the main
thread, which the picker needs free.

## Seen in the Simulator on 11/12/2026

iPhone 18 Pro Simulator, iOS 27.2, a debug build from `tools/ios-simulator.sh`
at the `1.14.13` work. A folder `Notas` with one note, `ideias.md`, in On My
iPhone, outside the application's container:

1. Open Folder showed the system picker; the folder was picked and opened, and
   the index kept a grant of 1,232 bytes. Nothing was written into the folder,
   and the note's SHA-256 was unchanged after it was opened.
2. A line typed in the editor was saved into the folder.
3. Force-quitting and starting again brought the workspace back, with the note
   in its tab.
4. The folder was renamed in Files, and later again on disk with the
   application closed. Each start opened the same workspace (same id), the
   banner said "de “Notas da ” para “Notas da casa”" in Portuguese, the welcome
   list and the status bar showed the new name, and the note was the one saved
   in step 2, byte for byte.
5. With the folder removed, the start ended on the welcome screen saying the
   folder is not reachable and to choose it again; the entry stayed in the list.
   A copy put back at the same place was not reached by the old grant (it is
   another folder), and choosing it again with Open Folder opened the same
   workspace with a new grant.
6. Closing the workspace from the menu returned to the welcome screen; opening
   the entry from the list opened it again through its grant.

Two things the walk showed were fixed in the same version: the banner and the
welcome screen were drawn in the phone's language before the settings chose
Portuguese, and the banner printed both absolute paths.

## What remains

- **iCloud Drive.** No `NSFileCoordinator`: once access is held the folder is
  served by `LocalFs`. That is right for On My iPhone and wrong for iCloud
  Drive, where a file can be a placeholder the system downloads on demand and
  another process may be writing it. A picked iCloud folder may list files that
  cannot be read yet. The Simulator had no iCloud account, so nothing of it was
  tried. Whether the first usable version accepts iCloud folders before
  coordination exists is a question on the board.
- **Third-party providers** (a file provider from another app) were not tried.
- **Choosing a moved folder again after its grant named nothing makes a new
  workspace**, without the old identities, drafts and session.
- **"Open received workspace"** stays hidden on iOS: it opens a desktop
  `notes-sync-client` target, which has no place on a phone yet.
- **Only a device shows:** a grant revoked by the system or by removing the
  provider; a provider offline at start-up; a folder with thousands of notes;
  the application killed in the background while it holds access; and that the
  picker, the banner and the welcome message read well with VoiceOver.

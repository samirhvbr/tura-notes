# Acceptance — milestone 0.4

> **Status:** `ACTIVE` tracking document · Foundation integrated in 0.17.0.
> The usable mobile milestone is not complete.

PR #2 makes the trash crate a desktop-only dependency and reports
`Caps::LOCAL.trash = false` on iOS/Android. Mobile deletion therefore reports
`DeleteOutcome::Permanent`; the existing desktop trash and guarded atomic
write behavior are retained. ADRs 040 and 042 record the integration choices.

The regression gate cross-checks notes-model, notes-fs, notes-markdown,
notes-index and notes-core for **both** mobile platforms alongside the desktop
tests: an iOS simulator target, and — from 1.6.12 — every one of the four Android
ABIs. Android is checked per ABI rather than once because `notes-index` bundles
SQLite, and a C cross-compile is exactly what breaks on one architecture while
passing on another.

This is compilation evidence. It is not a running mobile app, and no acceptance
below is inferred from it.

The following implementation and owner checks remain pending:

- ~~Generated Android project~~ — **done at 1.6.11**: `tauri android init` produced
  `apps/notes-app/src-tauri/gen/android/`, 40 files of manifest, Gradle, Kotlin and
  resources, committed because ADR-042 calls them source. The generated
  `.gitignore` inside it excludes `build`, `local.properties`, `key.properties`
  and `keystore.properties`, so no build output and no signing material follows.
  ~~The Apple project still requires macOS.~~ — **done at 1.14.8**:
  `apps/notes-app/src-tauri/gen/apple/` is on `master`, generated with Tauri 2.13,
  with the privacy manifest and the Files-visible `Documents` folder.
- ~~Tauri mobile entry point~~ — **done at 1.6.16**: `run()` carries
  `#[cfg_attr(mobile, tauri::mobile_entry_point)]`, and CI checks the shell for
  arm64 Android alongside the core's four ABIs. ~~The generated **Apple** project
  still needs macOS.~~ — **done at 1.14.8**, see above; since then CI also checks
  the shell and `notes-ai` for the iOS Simulator (`cargo check`, which links
  nothing).
- ~~Full-screen editor, drawer navigation and Markdown keyboard toolbar~~ —
  **done at 1.6.14 and 1.6.15**: below 720px the sidebar leaves the flow and
  overlays, the editor takes the window, split view stacks, opening a note from
  the drawer closes it, and a Markdown row sits under the editor with the six
  marks a phone keyboard buries. Every action is a toggle and the logic is pure
  and tested; what remains untested is the CodeMirror dispatch, which needs a
  device.
- Application-container workspace flows and background flush.
- iOS security-scoped bookmarks, and Android SAF with persisted
  authorization — the Android half now has a written contract in
  [MOBILE-0.4.md](MOBILE-0.4.md) (`PROPOSED`), including the one thing that
  does not map: SAF has no atomic rename, so `write_atomic` cannot promise on
  a tree what it promises on a filesystem. The iOS half is built since
  `1.14.13` and was run in the Simulator, not on a device: its contract is
  [IOS-0.4.md](IOS-0.4.md) (`PROPOSED` until a device runs it), and what the
  Simulator showed is in the iOS section below.
- Revocation, moved documents, provider offline and reauthorization handling.
- Budgeted polling for providers without watch support.
- Real virtual-keyboard input: accents, dead keys, IME, selection, paste and undo.
- Physical-device and installed-release owner acceptance and repeat.

**No row above has been observed on a device or from an installed build.**
None of it waits on this desktop's firmware any more. `SVMDIS` still keeps the
x86_64 emulator off this machine ([OWNER-ACTS.md](OWNER-ACTS.md) §3), but since
ADR-092 (23/09) the Android emulator and the iOS Simulator run on the owner's
MacBook, where the emulator needs no KVM, and the physical device is an Android
phone over USB ([OWNER-ACTS.md §4](OWNER-ACTS.md#4-run-milestone-04-on-the-macbook)).
What every row waits for is that walk.

The Android project is on `master` (1.6.11) and has not been run: this Mac has
no Android SDK, and installing it is the owner's act
([OWNER-ACTS.md §4](OWNER-ACTS.md#4-run-milestone-04-on-the-macbook)).

## iOS: what the Simulator showed, and what a store build still needs

> **Status:** observation, not acceptance. A debug build from
> `tools/ios-simulator.sh`, ad-hoc signed, on an iPhone 17 Simulator; never a
> physical device. No row of the list above is ticked by this.

**11/12/2026, `1.14.8`, Xcode 27.2, iOS 27.2.** The app launches and the
welcome screen draws; "Create Workspace" makes `Documents/notes` in the
sandbox; a `.md` written into that folder from outside appears in the tree and
is indexed; killing the app and starting it again brings the workspace back.
The top bar and the drawer start below the status bar.

**12/10/2026, the branch at `1.11.8`, iOS 26.5**, not repeated on 11/12: a note
opened in CodeMirror, typed text reached the file, and the assistant's key was
saved to and read back from the iOS keychain.

**Seen on 11/12, and what became of it:**

- **A workspace was stored by absolute path, and the container moves.** iOS
  gives an installation a new container path across reinstalls, updates and
  restores; on 12/10 the welcome screen then called the workspace unreachable.
  **Fixed in `1.14.9`:** a workspace in the app's own `Documents` is also
  remembered by its place there, and its root is recomputed from the current
  container. In the Simulator on 11/12, installing the `1.14.9` build over
  `1.14.8` moved the container (`5FECE98A…` to `76E03682…`); the workspace came
  back with its note and its open tab, and the entry `1.14.8` had written was
  rewritten with its place.
- **Focusing the editor zoomed the page and shifted it sideways**, and it
  stayed shifted after the keyboard closed, with the rail and the status bar
  off screen. iOS does not shrink the layout viewport for the keyboard, so the
  Markdown row (`.mdbar`) sat under it. The branch recorded the same on 12/10
  as "the page scrolls sideways when the keyboard opens" and "inputs below 16px
  make iOS zoom the page". **Fixed in `1.14.10`:** the viewport tag says
  `maximum-scale=1.0`, and the app is sized to the visible part of the window
  while the keyboard covers it. In the Simulator on 11/12, with the keyboard
  open, the page kept its scale and position and everything down to the status
  bar and Device sync sat above the keyboard; closed, the page came back in
  place. Typing with accents, a dead key and an IME is still a device row.
  **Changed in `1.14.12`:** that tag also took pinch-to-zoom away, since a
  WKWebView honours it, so it is gone; on a touch screen the editor and every
  field typed into are at least 16px instead, the size under which iOS zooms
  into a focused field. In the Simulator on 11/12: focusing the editor left the
  scale at 1 with the Markdown row above the keyboard, and a slow two-finger
  spread zoomed the page to 1.78, which could be panned to either edge and
  pinched back.
- **Desktop wording on a phone.** The new-note dialog said to right-click a
  folder, the welcome screen and the settings offered "Check for updates" (an
  App Store app does not update itself), and "Open received workspace", which
  needs the desktop `notes-sync-client`, sat on the welcome screen. **Fixed in
  `1.14.11`:** on iOS the dialogs say to tap the ⋮ beside a folder, and the
  update line and the received-workspace button are not drawn; seen in the
  Simulator on 11/12 in English and Portuguese. Since `1.14.12` the ⋮
  button's accessible name, which VoiceOver reads, says to tap too, in the
  local and the server's tree; read from the page in the Simulator on 11/12 in
  both languages. Hearing it from VoiceOver is a device row.

**The folder picker, `1.14.13`.** "Open Folder" shows the system picker, and a
folder picked outside the sandbox is remembered by a security-scoped bookmark
kept in the application's workspace index, never in the folder
([IOS-0.4.md](IOS-0.4.md), ADR-115). In an iPhone 18 Pro Simulator on 11/12,
with a folder `Notas` in On My iPhone: the picker opened and the folder opened;
nothing was written into it, and its note kept its SHA-256 until it was edited;
an edit was saved into the folder; a force-quit brought the workspace and the
tab back; after the folder was renamed (in Files, and once on disk with the
application closed) each start opened the same workspace, said in Portuguese
where it had been and where it was, and showed the new name; with the folder
removed, the start said it was not reachable, kept the entry, and choosing the
folder again with Open Folder opened the same workspace; closing it returned to
the welcome screen, and the list opened it again through the grant. The walk
also showed the banner and the welcome screen drawn in the phone's language
before the settings chose Portuguese, and the banner printing absolute paths;
both were fixed in `1.14.13`.

**Observations for the owner's walk, not rows and not ticked:** only an iPhone
shows a grant the system revokes, a provider offline at start-up, a folder with
thousands of notes, the application killed in the background while it holds a
folder's access, and VoiceOver reading the picker, the banner and the welcome
message. An **iCloud Drive** folder was not tried (the Simulator had no
account): without `NSFileCoordinator` its placeholders may be listed and not
readable, and whether the first usable version accepts such folders is a
question on the board. Choosing a moved folder again after its grant named
nothing makes a new workspace.

**A store build (`--export-method app-store-connect`) still needs, in order:**

1. The owner's decisions: export compliance (`ITSAppUsesNonExemptEncryption` is
   deliberately unset: the app carries rustls and aws-lc-rs), the App Privacy
   answers, a privacy-policy URL and a support URL, and review notes for the AI
   assistant and the site sign-in.
2. The bundle id `br.com.samirhv.notes` registered under team `S65UBCTPN5`, an
   App Store Connect record, and a distribution profile. None of it was touched.
3. A build number that rises on every upload (`--build-number N`) and
   `--config '{"version":"X.Y.Z"}'`.
4. The privacy manifest's required-reason APIs read again from a release device
   archive: they were read on 12/10 at `1.11.8`, and aws-lc-rs has entered
   since (`1.14.0`).
5. A run on a physical iPhone, and TestFlight; and a decision on guideline 4.2
   (minimum functionality). Until `1.14.13` the only workspace was the app's
   own sandbox; it now opens folders the user picks, and the decision is still
   the owner's.

The owner explicitly requested proceeding to milestone 0.5 after merging this
foundation. That scheduling choice does not check off these mobile criteria.

# Changelog

Entries in the commit-message format (`version - short description in English`, see
[docs/versioning.md](docs/versioning.md)), newest first. **Each `##` heading is
literally the commit subject** — this file is the handoff artefact between
whoever does the work and whoever commits it.

Bodies are narrative: what changed, why, and what was measured. This file is
never rewritten.

## 1.14.20 - zbus 5.19.3 closes an advisory about a deadlock that this application could not hit

`dependency advisories` failed on the nightly of 01/01 (issue #194) for
RUSTSEC-2026-0752 (GHSA-jpqc-cvpm-8cx4), published the day before. Nothing in 1.14.19 had
changed; the database had.

**What it meant here: nothing.** The deadlock stops a program that *offers* a D-Bus
service and registers or removes objects while it answers a call. This application offers
none. `zbus` reaches it only through `keyring`, as a client of the system keychain, and
neither `secret-service` nor `zbus-secret-service-keyring-store` registers an object. The
update is here because a check that stays red stops being read.

The difference between the two versions was read. All of it is in the part that offers
services, with no new dependency, no build script and no `unsafe` code. In `Cargo.lock`
only `zbus` and `zbus_macros` move. `cargo update` also pointed thirteen dependencies of
other crates at other versions already in the lock; those were put back.

Saving and reading a credential was tried again with the `keyring` version of this lock,
on a session bus and a keyring of its own: both work. The complete local gate passed all
49 steps on Linux x86-64, with 883 workspace tests, none failing and 11 ignored. macOS,
iOS and native Windows run in the nightly.

## 1.14.19 - zbus 5.19.2 and zvariant 5.15.2 close two advisories that let another program cut the application off from the keychain

`dependency advisories` failed on the nightly of 30/12 (issue #192) for two RustSec
entries of the day before: RUSTSEC-2026-0740 in `zbus` and RUSTSEC-2026-0741 in
`zvariant`, which are one advisory of the project itself (GHSA-v9rf-3vmw-55xv). Nothing
in 1.14.18 had changed; the database had.

**What it meant here, on Linux.** `zbus` is how the system keychain is reached, over one
connection that lasts as long as the application. `dbus-daemon` passes on some messages
that `zbus` finds invalid, and before 5.19.2 one of them ended that connection. Any
program of the same user can send one. This is the same consequence as the advisory that
1.14.18 closed, by another road: that one was a flag or a field `zbus` did not know, and
this one is a message whose content it rejects.

Measured with a small program that uses the `keyring` version of this lock, on a session
bus and a keyring of its own, and one message whose type holds 34 arrays, two in each
structure (`dbus-daemon` counts only the arrays that follow each other):

| After the message | `zbus` 5.19.1 | `zbus` 5.19.2 |
|---|---|---|
| Reading a credential | fails, `Invalid signature` | works |
| Saving a credential | fails, `Invalid signature` | works |

The same message with 32 arrays, which is within the limit, breaks neither version.

`zbus` 5.19.2 also bounds the memory a message can take, and `zvariant` 5.15.2 returns an
error where some conversions used to panic. Their differences were read: no new
dependency and no build script. The only new `unsafe` code that ships is in one file of
`zvariant`, `shared_signature.rs`: each container points at its own part of a signature
that it also keeps alive, and nothing changes that signature afterwards.

In `Cargo.lock` only `zbus`, `zbus_macros`, `zvariant` and `zvariant_utils` move. `cargo
update` also pointed thirteen dependencies of other crates at older versions of
`windows-sys` and `getrandom` already in the lock; those were put back.

The complete local gate passed all 49 steps on Linux x86-64, with 883 workspace tests,
none failing and 11 ignored. macOS, iOS and native Windows run in the nightly.

## 1.14.18 - Integrate the reviewed Dependabot updates #181 to #190, with zbus past RUSTSEC-2026-0724

Dependabot opened ten pull requests on 28/12, and `dependency advisories` failed
on all of them for two crates that none of them touches. The same step had turned
master's nightly red that morning. It reads the RustSec database and the state of
crates.io when it runs, and both had moved since 1.14.17. Eight of the ten also
failed `contracts`, because the notices name every shipped version and a
Dependabot branch cannot regenerate them. All ten land here with the notices
regenerated, together with the two crates.

**`zbus` 5.19.0 → 5.19.1 (RUSTSEC-2026-0724, Linux).** One D-Bus message with a
flag or a header field that `zbus` does not know made it stop reading that
connection. Here `zbus` is how the system keychain is reached, over one
connection that lasts as long as the application, so after such a message the
sync and assistant credentials could not be read or saved until a restart. Any
program of the same user can send one. 5.19.1, published on 28/12, is the fix for
the 5 series, named in the project's own advisory (GHSA-pw6x-mf6v-82h4).

**`field-offset` 0.3.6 → 0.3.8.** 0.3.6 and 0.3.7 were withdrawn from crates.io
after 23/12, and the audit refuses a withdrawn crate. It comes with GTK on Linux,
for widget templates, which this application does not define. 0.3.8 was a day old,
so its whole difference was read: it closes a use-after-free that safe code could
reach, drops the build script, and adds no dependency.

**`trash` 5.4.2 (#187) is the one to know about.** It is the last release: its
maintainer now calls the crate unmaintained, security fixes included. It works, and
nothing has to change today, but the audit refuses an unmaintained crate as soon
as RustSec lists one, so a replacement is worth choosing before that day. Its
changes were read against `LocalFs::delete`, where a refusal by the trash becomes
a permanent deletion that the interface announces. On Windows it only recycles
now. By its own account, the call it used before deleted for good on a network
share without saying so, and asked its own question about an item too large for
the bin, whose "no" this application would have overridden. Both now come back as
a refusal, so what the interface announces is what happened. On Linux, seven
deletions with 5.4.0 and with 5.4.2 ended the same: a note with a space and an
accent in its name, a folder, links to a folder and to nothing, a name ending in
a dot, and a note and a link on another volume. The one difference is that the
other volume's receipts now hold relative paths, as the specification asks, so a
note deleted from a USB stick can be restored after it mounts somewhere else.
Windows and macOS were read and not run.

The other eight:

- **`notify` 9.0.1 (#186)** fixes the file watcher on Linux and macOS: a watch is
  kept when its folder is deleted and recreated, the deletion of a watched folder
  that is also reached through a link is reported, and an idle macOS watcher no
  longer wakes twice a second.
- **`thiserror` 2.0.24 (#189).** The pull request's title and notes say 2.0.24,
  but its lock carries 2.0.27, published that same morning. This takes 2.0.24.
- **`uuid` 1.30.0 (#183)** reorders its random sources. Only `v4` and `serde` are
  enabled here, so ids still come from the operating system.
- **`keyring-core` 1.1.1 (#181)** fixes the search of the mock store that only
  tests use.
- **`lucide-react` 1.96.0 (#190)** redraws six icons, none of the 30 imported here,
  and those come from unchanged modules.
- **`zustand` 5.1.1 (#184)** changes only the `persist` middleware, not used here.
- **`@types/react` 19.3.4 (#182), `@testing-library/user-event` 14.6.15 (#185) and
  `@tauri-apps/cli` 2.13.1 (#188)** are development dependencies.

The npm lock is the five pull requests put together field by field, and npm leaves
it unchanged. In `Cargo.lock`, `cargo update` also moved eight unrelated crates to
other versions of `windows-sys`, `getrandom` and `syn` already in the lock, as the
Dependabot branches did; those choices were put back.

Measured on Linux x86-64 with rustc 1.96.0 and Node 24.15.0: the complete local
gate passed all 49 steps in 6m18s, with 883 workspace tests, none failing and 11
ignored, Clippy with warnings denied for Linux and Windows, fresh RustSec and npm
audits with nothing to report, and 464 frontend tests in 50 files with the
production build. macOS, iOS and native Windows do not run here; the next nightly
runs them.

## 1.14.17 - A note can be printed: a button in its header, and the note alone on the paper

The owner looked for a print button and there was none. There is one now, in the
header of the open note, beside the preview toggle, and *Print the note* in the
command palette does the same. It has no shortcut: `Ctrl/Cmd+P` is Quick Open and
`Ctrl/Cmd+Shift+P` is the palette, and both were there first.

What goes to paper is the note as the preview draws it, dark on white, over as
many pages as it needs, with nothing of the interface. It comes from the text in
the editor, so what was typed a second ago prints, and nothing is saved or
written for it. With a note of the server's folder on screen, that note prints
and not the local one hidden behind it; with the graph open there is nothing to
print and the command is not offered.

The panes themselves could not be printed. They scroll, a printed scroller is cut
at its first screenful, and their colours are for a dark screen. The note is
mounted in a sheet of its own that exists only on paper. On macOS the page has no
`window.print()`, so the new `page_print` command opens the dialog from the
shell, and `capabilities/default.json` stays as it was
([ADR-116](docs/decisions.md#adr-116--the-note-is-printed-from-a-sheet-of-its-own-on-light-paper-by-a-command-of-the-shell)).

WebKit asked for three corrections, each found on paper and not in a test. A
table wider than the sheet made it shrink the whole note and still cut the table,
so a table's columns and type are now sized for the sheet. It ignores the rule
that keeps a heading with its text, so headings hold that room themselves. And
the second PDF of a session was offered as "Tura Notes" instead of the note's
name, because the dialog read the page title before the new one had arrived.

Tried in the application on macOS 27.2, with a note of 14 A4 pages that has a
task list, pictures, wide and long tables, a 90-line code block and a picture
taller than the sheet. The PDF was saved from the system's dialog twice, with the
window in the dark appearance and in the light one: the same text, all 14 pages
identical, no interface text, the last line present, and the note's file
byte-identical afterwards. A note on a local test server printed as itself while
a local note of the same name was open behind it. **Linux and Windows were not
run**: they take the path Tauri documents, `window.print()`, and row I18 of
[ACCEPTANCE-0.1d.md](docs/ACCEPTANCE-0.1d.md) is where they are walked. iOS and
Android have no print dialog in Tauri, so the button is not shown there; that was
not seen on a device either. Two limits stay: a table's header row is not
repeated on the next page, and a heading directly above a picture that fills a
sheet can be left alone on the page before it.

The complete local gate passed on macOS, 49 steps, run in parallel groups: 874
workspace tests with none failing and 11 ignored, 464 frontend tests in 50 files
with the production build, and Clippy with warnings denied for macOS and Windows.

## 1.14.16 - Integrate the reviewed lucide-react 1.94.0 and jsdom 31.3.0 from #169 and #177

When 1.14.14 landed, Dependabot rewrote two of its pull requests to releases
that review had left out: #169 to `lucide-react` 1.90.0 → 1.94.0 and #177 to
`jsdom` 31.2.0 → 31.3.0. #177 was green. #169 failed `contracts`, and the job
log gives one reason: `THIRD-PARTY-NOTICES.md is stale`. `lucide-react` ships in
the bundle, the notices name every shipped version, and a Dependabot branch
cannot regenerate them. The other 24 contracts of that step passed, and so did
every other job. It is what stopped eight of the eleven in 1.14.14, not an
incompatibility. `jsdom` is a development dependency, which the notices do not
list, so #177 never met it. Both land here with the notices regenerated.

`lucide-react` 1.91 to 1.94 add 18 icons and change nothing else that this
application loads. The 2,505 icon modules of 1.90.0 are byte-identical in
1.94.0, the 33 icons imported here among them. `jsdom` 31.3.0 removes
`window.XPathException` and the direct construction of `XPathExpression` and
`XPathResult`, as browsers do, and no test here uses XPath. It brings
`tough-cookie` 6.1.1, `whatwg-url` 17.3.2, `tldts` and `tldts-core` 7.6.9, and
adds `character-entities` 2.0.2. All of these are development dependencies, so
none reaches the bundle.

npm wrote the lock. Left to itself it chose `tldts` and `tldts-core` 7.6.10,
published on 19/12, which #177 had not taken, so it ran with `--before` set to
the day before that release. The result is byte-identical to master with the two
pull requests applied. `npm install --package-lock-only` with no date leaves it
unchanged, and `npm ci` installs it. In the notices, the only change is the
version of `lucide-react`, in two lines. `lucide-react` 1.95.0 and 1.96.0 came
out on 22/12 and 23/12, and are left for Dependabot to propose.

Measured on Linux x86-64 with rustc 1.96.0 and Node 24.15.0. The complete local
gate ran first on this change alone and passed 48 of its 49 steps; the other was
`rust advisories`, on the ammonia advisory of the entry below. With that fixed,
on the tree of this commit before this entry was written, all 49 passed in 4m51s:
native and Windows Clippy with warnings denied, 882 workspace tests with none
failing and 11 ignored, fresh RustSec and npm audits, the server, MCP and
co-tenant tests, byte preservation, the full-disk test, the notices, and 457
frontend tests in 49 files with the production build. macOS, iOS and native
Windows do not run here; a pull request's CI builds Linux and the Android core,
and the next nightly runs the rest.

## 1.14.16 - ammonia 4.2.7 stops a script link on MathML's `set` tag (RUSTSEC-2026-0716)

The local gate for this version stopped at `rust advisories`, on nothing the npm
updates of the entry above touch. RUSTSEC-2026-0716 (GHSA-ghm4-992v-x4fj) reached
the advisory database on 23/12, after that morning's nightly had passed, and it
names `ammonia` 4.2.6, the sanitizer of the Markdown preview. `set` is also an SVG
animation tag. ammonia recognized those by name alone, so a `<set>` inside
`<math>` got the SVG rules, which are not the ones that check a URL, and its
`href` could keep a `javascript:` address. Without this, `dependency advisories`
turns red on master at the next nightly, and on every pull request before that.

The preview was not exposed. The allowlist in `notes-markdown` has neither `math`
nor `set`, and allows `href` on `a` only. The policy is a bump all the same, never
an ignore (`.cargo/audit.toml` admits no vulnerability). 4.2.7 makes the two
functions that recognize an animation tag and a URL attribute look at the
namespace as well, and changes nothing else in the code. `cargo update -p ammonia
--precise 4.2.7` moves that one entry of the lock, version and checksum, and in
the regenerated notices only that version changes. The manifest's `4.2.5` already
admits it. Measured: `tools/audit-rust.py` reports this one advisory against
master's lock and nothing against this one.

## 1.14.15 - The updater page records the feeds at 1.14.12, verified from outside

`docs/updater.md` still opened with the reading of 11/12 at 17:39 UTC: macOS at
`1.14.6`, Linux at `1.12.22`, and a paragraph saying macOS was ahead. That
stopped being true the same evening. Read back over HTTPS on 21/12 at 18:35
UTC, the macOS, `.deb` and AppImage feeds all serve `1.14.12`, signed between
22:07 and 22:10 UTC on 11/12; the `.rpm` feed is still `1.11.17` (D09-05).

The page now opens with that reading, measured end to end rather than from the
feeds alone. Each of the three payloads was streamed once from its URL into
`tools/updater-verify`, against the key the application pins, and into
`shasum -a 256`, with nothing written to disk. Each verifies as `1.14.12` and
is refused as `1.14.11`, and a truncated payload fails the signature itself.
The `.deb` and AppImage SHA-256 values are the ones `/p/tura-notes` lists; that
page names `1.14.12` as the latest release, and nothing after it is in a feed.

The 11/12 reading stays as the record it is, with its paragraph about macOS
being ahead corrected to say when that ended. The page does not say who
published `1.14.12`: no session on this Mac records it and the owner has not
said. It records what this Mac does hold, which is the macOS half: the bundle
left in the main checkout at 22:07 UTC has the published payload's SHA-256. The
queue's desktop-update row and the two feed lines of `.loop/STATUS.md` move to
the same reading.

## 1.14.14 - Integrate the reviewed Dependabot updates #167 to #177

Dependabot opened #167 to #177 on 14/12. #167, #174 and #177 were green. The
other eight failed only `contracts`, at `tools/third-party.py --check`: the
notices name every shipped version, and a Dependabot branch cannot regenerate
them. A merge from GitHub's button would also have moved master with no version
and no Release (1.11.24). All eleven land here together, the way 1.12.22 took
#144 to #151, and none is left out.

`rusqlite` 0.44.0 (#173) is a minor version under 1.0, so it was allowed to break
the API, and it did in places: `ToSql` was refactored, the virtual-table API lost
its lifetime and now requires `Send`, the SQL string builder implements
`std::io::Write` instead of `std::fmt::Write`, and the `chrono` adapter is
deprecated. None of that is used here. `notes-index` is the only crate that calls
rusqlite, through `params!`, `prepare`, `query_row`, `query_map`, transactions
and the `user_version`, journal and foreign-key pragmas. It has no `ToSql` or
`FromSql` of its own, no virtual table and no `chrono` feature, and it compiles
unchanged. `libsqlite3-sys` 0.41.0 comes with it and bundles SQLite 3.55.0 in
place of 3.54.1. The index and registry schemas and their `user_version` do not
change, so nothing is rebuilt on upgrade. `sqlite-wasm-rs` moves from rusqlite to
`libsqlite3-sys`, 0.6.3 to 0.7.0. It is built only for `wasm32-unknown-unknown`,
which nothing here targets. It stays in the notices because the script walks the
dependency graph without filtering by target. The nine `notes-index` storage
tests run on the new SQLite. They cover the schema migrations, the refusal of a
future schema, the FTS5 search and the registry snapshots.

`ammonia` 4.2.6 (#175) sanitizes the URLs in `<source srcset>` and in the `cite`
attribute of `blockquote`, `q`, `ins` and `del`. It also resolves URLs inside
nested CSS functions in sanitized styles. The preview's allowlist in
`notes-markdown` allows none of those attributes. It keeps `style` only on table
cells, and only as one of three exact alignment strings. So neither fix reaches
this configuration. The fix that does reach it removes quadratic parsing time on
tables with many foster-parented children. The preview sanitizes whatever HTML a
note holds, so that was a note that could make it slow.

`apple-native-keyring-store` 1.0.3 (#170) reports one more common keychain
error, a duplicate item, as what it is rather than as a platform failure.
`notes-ai` names that store on iOS for API keys and the site credential (1.14.8).
#170's lock also takes `keyring-core` 1.1.0, so it contains #171. That release
adds named stores and creating an entry in a given store, which nothing here
uses. `objc2` 0.6.5 (#168) is one fix cherry-picked onto 0.6.4, for the iOS
folder picker's bindings (ADR-115). `rust` 1.100.1-bookworm (#167) is the
server's build stage, pinned to the digest Dependabot reviewed. Docker Hub
re-pushed that tag on 19/12, so the tag now names another digest, but the pinned
one is still served (an OCI index, HTTP 200). The runtime image,
`debian:bookworm-slim`, does not change.

On the frontend, `lucide-react` 1.90.0 (#169) and the two CodeMirror packages are
what ship in the bundle. lucide 1.77 to 1.90 add and redraw icons. The 33 that
this app imports are all still exported, and the typecheck refuses a missing
export. `@codemirror/view` 6.44.3 (#172) fixes a regression where a change at the
end of the document could add a spurious trailing newline. A newline the user did
not type is exactly the kind of write the byte-preservation rule exists to
refuse. It also hides the iOS selection
handles while the editor is not focused, and steadies momentum scrolling on iOS.
`@codemirror/lang-markdown` 6.5.3 (#176) lets `pasteURLAsLink` wrap selected
markup. Nothing here calls it, and #176 also raises the declared range from
`^6.3.0` to `^6.5.3`. `vitest` 5.1.2 (#174) and `jsdom` 31.2.0 (#177) are
development dependencies. jsdom 31.1 added `window.matchMedia`. `stores/ui.ts`
asks for it only when it exists, and the tests that depend on it stub `window`
themselves. A jsdom window, at its 1024 × 768 virtual screen, reads as wide,
just as the missing function did.

Neither lock is exactly what its package manager regenerated. The differences
were set back to what the pull requests reviewed, as 1.12.29 did for
`@rolldown/pluginutils`. Cargo re-resolved after the rusqlite manifest change.
It moved `cssparser-macros` from `syn` 3.0.5 to 2.0.119 and `tempfile` from
`getrandom` 0.4.3 to 0.3.4: both edges are ranges (`>=2,<4` and `>=0.3,<0.5`),
and both versions were already in the lock. It also chose `sqlite-wasm-rs`
0.7.1, published after the review. The two edges go back to master's, and
`sqlite-wasm-rs` is pinned to the reviewed 0.7.0. The result is byte-identical
to master with #168, #170, #173 and #175 applied, and `cargo metadata --locked`
accepts it. `npm install` chose versions published since 14/12: `jsdom` 31.3.0
(which adds `character-entities`), `lucide-react` 1.94.0, `lru-cache` 11.6.4,
`tldts` and `tldts-core` 7.6.10, `tough-cookie` 6.1.1 and `whatwg-url` 17.3.2.
It also moved `magic-string` under vitest from 1.4.5 to 1.5.2. The lock is
master plus the five pull requests' entries instead, compared entry by entry.
`npm install --package-lock-only` leaves it byte-identical, so npm accepts it as
its own resolution, and `npm ci` installs it. The notices are regenerated from
both locks.

Measured on the tree of this commit, on Linux x86-64 with rustc 1.96.0: the
complete local gate passed all 49 steps in 5m04s. That covers native and Windows
Clippy with warnings denied, and 882 workspace tests passed, 0 failed and 11
ignored. It also ran fresh RustSec and npm audits, the server, MCP and co-tenant
tests, byte preservation, and the full-disk test on a real tmpfs in a user
namespace. Then the generated IPC types, the notices, and 457 frontend tests in
49 files under `vitest` 5.1.2, with the production build. macOS, iOS and native
Windows do not run here. A pull request's CI builds Linux and the Android core,
and the next nightly runs the rest. The device-only parts of the iOS fixes in
`@codemirror/view` and the keychain store are first seen on a device.

## 1.14.13 - The iOS folder contract, the 0.4 acceptance notes, the roadmap and the queue index record the picker

`docs/IOS-0.4.md` is new: what the user does, what is remembered and where,
the three reopening rules, how long access is held, the four commands, the
walk in the Simulator, and what remains. Its status is `PROPOSED`, by the rule
`MOBILE-0.4.md` sets for a mobile adapter: `ACTIVE` once a device has run it,
and none has.

The walk, in an iPhone 18 Pro Simulator on 11/12 with a folder in On My
iPhone: the picker opened and the folder opened, with nothing written into it
and its note's SHA-256 unchanged until edited; an edit was saved into it; a
force-quit brought the workspace and its tab back; two renames (in Files, and
on disk with the app closed) each opened the same workspace, said where it had
been and where it was, and showed the new name; with the folder removed the
start said it was unreachable and kept the entry, and choosing it again
reopened the same workspace; closing it returned to the welcome screen, and the
list opened it again. `ACCEPTANCE-0.4.md` records that as observations, with
the device-only ones and iCloud Drive listed for the owner's walk; no line is
ticked. `ARCHITECTURE.md` lists the new commands and says the picked folder is
served without file coordination for now. The roadmap's 0.4 section and the
queue index's 0.4 row say what exists; the queue keeps iCloud coordination,
Android SAF and the device walk.

## 1.14.13 - The first screen follows the language chosen in Settings

`t()` reads the locale from a module variable, which the settings store sets
when the settings load. A screen drawn before that kept the system's language
until something else redrew it. On a cold start with no workspace to restore,
or with one that could not be reached, the welcome screen stayed in English on
a phone set to English while Settings said Portuguese; seen in the Simulator
during the folder-picker walk. `App` now subscribes to the chosen language, so
the app is redrawn once it is known. Nothing changes where the system language
and the setting agree. No test: it is a redraw, checked on screen.

## 1.14.13 - On iOS the welcome screen and the workspace menu open folders through the picker and say when a folder moved

On iOS "Open Folder", on the welcome screen and in the workspace menu, now
shows the system picker and opens what was picked; a cancel changes nothing.
"Create Workspace" still makes the folder in the app's `Documents`. A
remembered folder opens by its id, so that the core reaches it through its
grant; when the grant cannot reach it, the welcome screen adds that the folder
is to be chosen again with Open Folder and stays in the list until then.

When the grant found the folder somewhere else, a banner says the folder was
renamed or moved and that Tura followed it, from where to where, and that it
is the same workspace. It names the two places by what differs between them,
not by two absolute paths, and it is worded when it is drawn: the restore
happens before the settings load, and worded earlier it came out in the
phone's language instead of the one chosen in Settings. Both were seen in the
Simulator and fixed before this commit. The welcome test now opens through the
picker on iOS and asserts the dialog plugin is not called. No other test: the
rest is wording and wiring, checked on screen in the Simulator in Portuguese.

## 1.14.13 - On iOS Open Folder shows the system folder picker and holds the picked folder's access

The shell's half of ADR-115, in `src-tauri/src/ios_folder.rs`, with `objc2`
rather than a Swift plugin so that the CI's iOS job type-checks it on every
full plan: `UIDocumentPickerViewController` for folders, the bookmark made
from the picked URL and resolved at reopening (stale ones made again), and
`startAccessingSecurityScopedResource` balanced by one stop. The open
workspace's access is held until it closes or another opens; an open that
fails lets go of what it started; a folder picked and not opened is discarded
with its access.

Four commands: `workspace_pick_folder` (async, because a synchronous command
runs on the main thread the picker needs), `workspace_open_picked`,
`workspace_pick_discard` and `workspace_reopen`. Picking and opening are
separate so that the workspace menu leaves the open workspace only after a
folder was picked, through the same unsaved-text guard as every switch. Off
iOS the picker command answers unsupported and the rest behave as before.

The objc2 crates are the ones Tauri's iOS runtime already links, with only the
classes this uses: the lock gained five dependency lines and no package, and
the third-party notices do not change. No test of its own: it talks to UIKit,
and it was run in the Simulator (`docs/IOS-0.4.md`).

## 1.14.13 - On iOS a picked folder is remembered by its grant, followed when it moves, and asked for again when it is lost

Until `1.14.12` a workspace on iOS could only be a folder inside the app's own
sandbox, because iOS hands an app another folder only through its picker, as a
security-scoped URL whose path opens nothing after a restart. What reaches the
folder again is a bookmark, bytes the system resolves back into the folder even
after a rename or a move. This commit is the core's half (ADR-115): where the
bookmark is kept, and what each answer of the platform means.

The bookmark is a new field of the workspace entry in `workspaces.json`, hex,
in the app's own data: never in the folder and never in `.notes/`, so nothing
is written among the user's notes. `recent_workspaces` strips it, so the page
never holds it. `open_granted_workspace` stores it when a picked folder opens
(not for a folder inside the sandbox, which its place already finds), and
`reopen_workspace(id, resolve)` opens a remembered entry through it, as does
`restore_last_workspace_with` at start-up. The platform's answer arrives as a
`BookmarkResolution`, and three rules apply: a renewed bookmark replaces a
stale one; a bookmark that names the folder somewhere else moves the entry
there before the folder is adopted, so it opens as the same workspace, with
its note identities, drafts and session, takes the folder's new name, and
`WorkspaceInfo::moved_from` says where it was; a bookmark that names nothing
is `Unavailable`, and the entry is kept, bookmark included, for the user to
choose the folder again.

**Proof both ways.** `crates/notes-core/tests/granted_folder.rs` drives the
rules with a fake platform. Each fails when its rule is reverted: without the
move, the renamed folder opens as a new workspace; without the renewal, the
stale bytes stay; without keeping the entry, the unreachable folder is
forgotten; and without the rename of the entry (found in the Simulator, where
the welcome list kept the old name), the assertion that the remembered name
follows the folder fails.

## 1.14.12 - On iOS the ⋮ button's accessible name says to tap

The ⋮ beside each row of the file tree, and of the server's tree, is named for
a screen reader "{path} — right-click for rename, duplicate, move and
delete". `1.14.11` gave the dialogs touch wording on iOS but left this one,
so VoiceOver would have read "right-click" on a phone.

`actionsHint` in `explorer/Tree.tsx` now picks the name: on iOS, which
`inSandbox()` answers as `1.14.11` does for the dialogs, it is "{path} — tap
for rename, duplicate, move and delete" ("toque para renomear, duplicar, mover
e excluir"); everywhere else it is the desktop's sentence, unchanged. Both
trees and both places each uses it, the button's `aria-label` and the menu's,
go through it. Read from the page through the Simulator's web inspector on
11/12, in English and in Portuguese: the button carries the new sentence. The
Accessibility Inspector was not used, and hearing it from VoiceOver stays a
device row in `ACCEPTANCE-0.4.md`, whose note about the old wording is
replaced. No test: it is a label.

## 1.14.12 - On a phone pinch-to-zoom works again, and focusing a field still does not zoom

`1.14.10` stopped iOS from zooming the page into the editor by adding
`maximum-scale=1.0` to the viewport tag. A WKWebView honours that limit
(`ignoresViewportScaleLimits` is off by default), so it also took pinch-to-zoom
away from whoever needs the text larger. The tag no longer limits the scale.

What made iOS zoom is a focused field whose text is under 16px, and the
editor's default is 14px. So on a touch screen (`pointer: coarse`) the editor
and every text field are at least 16px: `max(16px, 1em)`, so that an editor
size above 16px in Settings still wins. A mouse keeps the sizes it had, and the
desktop layout does not move.

In the iPhone 18 Pro Simulator on 11/12, read from the page through the
Simulator's web inspector as well as seen on screen: the editor's text is 16px;
focusing it, with the on-screen keyboard open, left the scale at 1 and the
Markdown row above the keyboard; a slow two-finger spread over the text zoomed
the page to 1.78, the zoomed view could be panned to either edge, and pinching
back returned it to 1. The 1.14.11 build, before this change, ignored the same
gesture. `trackVisualViewport` needed no change: while zoomed, `innerHeight`
shrinks with the visual viewport (491 and 491), so it does not mistake a pinch
for the keyboard, and its comment now says so. No test: this is CSS and a meta
tag, checked on screen.

## 1.14.11 - The roadmap and the queue index record what the Simulator led to

The 0.4 paragraph of `docs/roadmap.md` and the 0.4 row of `.continue/README.md`
now name the three things the iPhone Simulator showed on 11/12 and the version
that fixed each: the workspace found again after the container moves
(`1.14.9`), the keyboard zoom and sideways shift (`1.14.10`), and the desktop
wording (`1.14.11`). What stays open is unchanged: the iOS folder picker, the
physical device with distribution signing and TestFlight, and Android, which
has not run because this Mac has no Android SDK. The queue index is restamped
at `1.14.11`.

## 1.14.11 - On iOS the screens no longer use the desktop's wording

In the iPhone Simulator on 11/12 three things on screen were the desktop's.
The new-note and new-folder dialogs said to right-click a folder, which a phone
cannot do. The welcome screen and Settings offered "Check for updates", though
an App Store app is updated by the store and the app's own updater is
desktop-only. And "Open received workspace" sat at the foot of the welcome
screen, though it opens a folder that a desktop `notes-sync-client` writes,
chosen with a folder picker that iOS does not have.

`app/platform.ts` now reads, once and before the first screen is drawn,
whether the app runs in a sandbox with no folder chooser. The answer comes from
the `sandbox_root` command, the same one that makes "Create Workspace" use the
app's own folder on iOS. Where the answer is yes, the two dialogs say to tap the
⋮ beside a folder; the update line ("You are running X. Check for updates") is
not drawn, and the running version stays in Settings under Diagnostics; and the
received-workspace button is not offered. Where the answer is no, cannot be
read, or takes more than a second, nothing changes: that is the desktop. The two
dialog prompts also gain the period they were missing, in both languages.

Text only, so no new test: the frontend tests of `app/` and `explorer/` pass
unchanged (178), and the screens were checked in the Simulator in English and
Portuguese. One desktop phrase is left: the ⋮ button's accessible name still
says "right-click for rename, duplicate, move and delete", which VoiceOver
would read. It was not in this pass and is recorded in `ACCEPTANCE-0.4.md`.
No acceptance line is ticked.

## 1.14.10 - On a phone the keyboard no longer zooms or shifts the page, and the Markdown row stays above it

In the iPhone Simulator on 11/12, focusing the editor zoomed the page and
shifted it sideways; it stayed shifted after the keyboard closed, with the rail
and the status bar off screen, and the Markdown row (`.mdbar`) sat under the
keyboard. Two causes, two changes, and no new test: it is layout, checked on
the screen.

**The zoom.** iOS zooms the page into a focused text field whose text is under
16px, and the editor's default is 14px. The viewport tag now says
`maximum-scale=1.0`, so focusing the editor leaves the scale alone. That also
means the page is not meant to be pinch-zoomed; the editor's font size in
Settings is the way to bigger text. A desktop ignores the tag.

**The keyboard.** iOS does not shrink the layout for the on-screen keyboard: it
covers the bottom of the page, and the web view scrolls the document to show
the caret. `app/viewport.ts` now sizes the app to the visible part of the
window while something covers it (`--viewport-height`, from
`visualViewport`, read by `.sync-shell`) and puts back any scroll of the
document. With the keyboard closed, or on a desktop, the variable is unset and
the app is the window's height, as before.

**Seen in the Simulator** (iPhone 17, iOS 27.2, the `1.14.9` build plus this
change): with the keyboard open, the page keeps its scale and position, and the
rail, the tabs, the editor with the caret's line, the Markdown row, the status
bar and Device sync all sit above the keyboard; with it closed, the page comes
back in place. A two-finger spread in the Simulator did not zoom the page; it
was taken as a tap, so it says nothing about pinch-to-zoom on a device. The
first captures after a rebuild were blank, which was the debug build still
starting (about half a minute), not this change: with the change taken out the
screen was blank for the same time. No acceptance line is ticked.

## 1.14.9 - On iOS a workspace in the app's own folder is found again after the container moves

iOS gives an installation a container under a random name and does not keep
it: a reinstall, an update or a restore from a backup puts the same `Documents`
somewhere else. The registry stored the workspace by its absolute path, so
after a move the welcome screen called the workspace unreachable, and opening
the new path made a new workspace: the note identities, the session and the
drafts kept under the old id were no longer reached, and nothing said so. It
was seen in the Simulator on 12/10, after a reinstall.

A workspace entry now also keeps its place relative to the sandbox's
`Documents` (`sandbox`, empty for `Documents` itself; the generated TypeScript
type leaves it out, as the page has no use for it). On iOS the app names its
`Documents` before the page loads, and every read of the registry recomputes
the root of such an entry from the current container. An entry written by 1.14.8 or earlier knows only the absolute path:
when that path is the `Documents` of a container next to the current one
(`…/Application/<other name>/Documents/…`), it is the same folder under
another name, and it is adopted as such and written back with its place. A
folder anywhere else is left alone, and on the desktop nothing changes. If the
app cannot name its `Documents`, it keeps the absolute path, as before.

**Proof both ways.** A new test moves a fake container twice (A to B with a
registry as 1.14.8 writes it, then B to C with one this version writes) and
checks the same workspace id, the same note identity and the same session tab
after each move, and that no second entry appears; a second test checks that a
workspace outside the sandbox keeps its root. With the recomputation switched
off, and separately with only the sibling-container match removed, the first
test fails at the first move with "the registry still names the old
container".

**Seen in the Simulator** (iPhone 17, iOS 27.2): installing this build over
the `1.14.8` one moved the container from `5FECE98A…` to `76E03682…`. The app
came back to the workspace with its note and its open tab, and the registry
entry that `1.14.8` had written now names the new container and carries its
place (`notes`). `docs/ACCEPTANCE-0.4.md` records it; no acceptance line is
ticked.

## 1.14.8 - The iOS Simulator is run by a script, and the 0.4 pages say what it showed

`tools/ios-simulator.sh` builds the frontend, the Rust static library for
`aarch64-apple-ios-sim` with `tauri/custom-protocol` (the frontend is embedded,
so no dev server is needed) and the version stamped through `TAURI_CONFIG`
(ADR-035), then runs `xcodebuild` with the project's "Build Rust Code" phase
made a no-op, signs ad hoc (no identity, no keychain), installs and launches.
It takes the device as a name or a UDID. It was written on 12/10, when the
Tauri CLI refused every Simulator build on a Mac whose Simulator runtime was
older than the SDK. That Mac now has Xcode 27.2 with the 27.2 runtime, so the
header says the mismatch is gone, and that the script is kept because it needs
no dev server and no CLI options server; whether `npm run tauri -- ios dev`
works here now was not tried.

The pages that described the Apple project as missing are corrected:
`docs/ACCEPTANCE-0.4.md` (the project is done at this version, and a section
says what the iPhone 17 Simulator showed today and what a store build still
needs), `docs/MOBILE-0.4.md`, `docs/OWNER-ACTS.md` section 4 (the iOS steps run
the existing project instead of generating it), `docs/roadmap.md` and the 0.4
row of `.continue/README.md`. No acceptance line is ticked: the Simulator is
not a device.

What the Simulator showed that this version does not fix, each with a version
of its own next: the workspace registry stores the container's absolute path,
which iOS moves; focusing the editor zooms the page and shifts it sideways,
the Markdown row sits under the keyboard, and the page stays shifted after the
keyboard closes; and desktop wording on the phone.

## 1.14.8 - CI checks the assistant crate and the Tauri shell for the iOS Simulator

The `iOS simulator core` job had to leave `notes-ai` out, because `keyring` 4
did not build for iOS without the store this version names. It now checks
`notes-ai` with the rest of the core, and in a step of its own the Tauri shell,
`notes-app`, as the Android job already checks it on arm64. Both are
`cargo check --locked --target aarch64-apple-ios-sim`.

**What this proves, and what it does not.** `cargo check` compiles every
crate, the C in SQLite and aws-lc included, and links nothing. A symbol missing
at link time, the Xcode project, signing, and anything the app does when it
runs are proved only by a real build and a run (`tools/ios-simulator.sh`),
never by this job. The comment in `ci.yml` says so. And the job runs only on a
full CI plan (an `X.Y.0`, the nightly, a dispatch, or a pull request labelled
`full-ci`), so a `Z` push like this one does not run it on its own.

## 1.14.8 - API keys and the site credential are kept in the iOS keychain

Compiling for iOS was not enough for the keychain. `keyring`'s `v1` mode,
the one this application uses, installs a store on macOS, Windows and Linux
and deliberately none on iOS or Android, where `Entry::new` answers
`NoDefaultStore`, which the application turns into "the assistant and the site
sign-in are unavailable". On iOS `notes-ai` now sets the "protected data"
store up once, through `keyring-core` (the layer `keyring` wraps, version 1,
the one `keyring` 4 already uses, so `Cargo.lock` gains an edge and no
package), and builds the same `keyring::Entry` the rest of the code uses.
Every other platform goes through `keyring::Entry::new` and
`Entry::store_status` as before. The two places that make an entry, the key
store in `notes-ai` and `credentials.rs` in the shell, now share
`notes_ai::new_entry`, and the availability check shares `store_status`.

On 12/10, on the branch, an ad-hoc-signed Simulator build accepted a throwaway
key and read it back as saved. That was not repeated today. Not observed at
all: a build signed for a device, which the store's documentation says some of
its features need.

## 1.14.8 - The top bar clears the status bar on a phone

`index.html` asks for `viewport-fit=cover`, so on an iPhone the page starts
under the status bar. Only the drawer padded itself for
`safe-area-inset-top`. `.sync-shell`, the one wrapper both the welcome screen
and the workspace sit inside, now has `padding-top: env(safe-area-inset-top,
0px)`, with `box-sizing: border-box` so its `100vh` stays 100vh. The inset is
zero wherever there is no notch, so the desktop is unchanged. On the iPhone 17
Simulator today the workspace's top bar and the drawer start below the clock
and the Dynamic Island.

## 1.14.8 - On iOS a workspace is created in the app's own folder, as there is no folder chooser

The dialog plugin answers a directory pick on mobile with
`FolderPickerNotImplemented`. On the branch, which awaited it with no catch,
both welcome buttons did nothing; on `master` the refusal is caught and shown
as an error. Either way, neither button could open anything on a phone.
`docs/SCOPE.md` section 14 already says what mobile does: "Create Workspace"
is the app's sandbox, and "Open Folder" is a native bookmark adapter that does
not exist yet. This is the sandbox half and nothing more.

A command, `sandbox_root`, answers the application's `Documents` folder on iOS
and `None` elsewhere. Android is left out on purpose: Tauri's `document_dir`
there is the shared `Documents` of external storage, not the app's own folder,
so Android waits for the SAF adapter. The welcome screen asks it first and
falls back to the picker on `None` or on a failure of the command, so the
picker is never withheld on desktop. The command is in the `ARCHITECTURE.md`
command table. The two welcome tests mock the call as desktop; a third asserts
that on mobile the workspace is created under the sandbox and the picker is
never consulted.

Seen today on the iPhone 17 Simulator, iOS 27.2: "Create Workspace" made
`Documents/notes`; a Markdown file written into that folder from outside
appeared in the tree and was indexed; and after the app was killed and
started again, the workspace came back open.

## 1.14.8 - The Xcode project for iOS is generated and committed, with its privacy manifest

`apps/notes-app/src-tauri/gen/apple` is committed for the reason ADR-042 gives
for the Android project of `1.6.11`: it is source, not build output. No new
ADR: that one already decides it. Its own `.gitignore` keeps `build/`,
`Externals/` (the Rust static library) and `xcuserdata/` out.

The branch's project came from Tauri 2.12.1. It was not copied: the project was
generated again with Tauri 2.13's `tauri ios init`, and the branch's two
deliberate files were carried onto it, `project.yml` (the Files-visible
`Documents` folder, iPhone and iPad from one build, and
`ITSAppUsesNonExemptEncryption` deliberately unset, each with its reason in the
file) and `notes-app_iOS/PrivacyInfo.xcprivacy`; then `xcodegen` 2.49.0 wrote the
Xcode project from them. Against the branch, the differences are what
`xcodegen` 2.49 writes on its own (`LastUpgradeCheck` 1600, an explicit
`buildArchitectures`, two empty placeholder groups gone) and the comment on
export compliance, which now names aws-lc-rs, the TLS provider since
`1.14.0`, instead of *ring*.
The icons are `master`'s. `bundle.iOS` in `tauri.conf.json` names the team
(`S65UBCTPN5`) and the floor (`minimumSystemVersion` 17.0, `docs/SCOPE.md`
section 3); the identifier stays `br.com.samirhv.notes`.

The privacy manifest's required-reason APIs (FileTimestamp and DiskSpace) were
read on 12/10 from a release device archive of `1.11.8`. aws-lc-rs has entered
since, and the scan was not repeated: it needs a release archive for the
device, and `docs/ACCEPTANCE-0.4.md` lists it before any store upload.

Built and run today: `tools/ios-simulator.sh` (the last commit of this version)
compiled the shell, built this project with `xcodebuild` and launched it on an
iPhone 17 Simulator, iOS 27.2, in 2 min 37 s, 1 min 40 s of it the Rust
build.

## 1.14.8 - The Tauri shell compiles for iOS

First of seven commits that bring the branch `backup/ios-bringup` (`1.11.8`,
12/10) to `master`, replayed on `1.14.7` one subject at a time. The branch's
icon commit is not replayed: `master` has carried alpha-free iOS icons since
`1.12.17`.

`cargo check --target aarch64-apple-ios-sim -p notes-app` fails on `master` at
`1.14.7`, measured today: `keyring` 4 pulls in `apple-native-keyring-store`,
which stops the build with `compile_error!("The protected feature is required
on iOS")`. `notes-ai` owns the keychain, so it now depends on that crate for
`target_os = "ios"` with the feature on, and `Cargo.lock` gains that one edge.
This only makes the code build: `keyring` still installs no store on iOS, so
keys and the site credential are not usable yet (the keychain entry of this
version). And `updater::misplaced`'s non-macOS twin was dead code on a phone,
which `-D warnings` turns into a failure; it is now
`cfg(all(desktop, not(target_os = "macos")))`.

Nothing else needed a cfg, including what reached `master` after the branch
was cut: the aws-lc-rs TLS of `1.14.0` builds for the Simulator, the deep-link
plugin of `1.13.5` is a macOS-only dependency, and Tauri 2.13 compiles as it
is. With the whole replay in, `cargo clippy --target aarch64-apple-ios-sim
-p notes-ai -p notes-app -- -D warnings` is clean (38 s on this Mac, warm).

## 1.14.7 - The updater page and the queue index record the macOS feed at 1.14.6

The macOS feed served `1.14.0` since 10/12, so an installed copy had none of
what `1.14.1` to `1.14.6` fixed: the proxy that intercepted the assistant's
traffic to a provider on the same machine (`1.14.3`), device sync telling a
sending device that more was waiting (`1.14.4`), a deleted note's draft
recovery reporting a failure after it had saved the copy (`1.14.5`), and a
sync pass that stopped after one page (`1.14.6`). `./build-local.sh --publish`
ran again from a clean worktree, now at `115c09c`, the same way it did for
`1.14.0` (`.loop/SCOPE.md`, the owner's authorisation of 17/09). This commit
records what was read back; the publication itself changed no file in the
repository.

**Before building**, nothing was missing. `tools/updater-release.py preflight`
signed a probe with the updater key; the keychain holds the `Developer ID
Application` identity the build signs with and the notarisation credential
(under `shvia-notarize`, the fallback name `build-local.sh` documents); and
the publish helper on `webs` answered `sudo -n -l … tura-publish check` without
a password.

**One run, no retry.** It started at 17:30:06 UTC and ended at 17:33:45, rc 0:
3 min 00 s of `tauri build` (compile, sign, notarise the app, staple), 29 s of
verification, during which the DMG itself was notarised and stapled, and 5 s
of upload and ingestion. Nothing asked for a password and no system window
waited. The `hdiutil` "Resource busy" that stopped the first `1.14.0` run did
not recur, with the one-minute load average between 9 and 54 (median 22, 15
samples) from other work on the machine.

**Read back from outside at 17:39 UTC.** `darwin-aarch64-app.json` announces
`1.14.6`; its trusted comment is
`timestamp:1797010420 file:TuraNotes.app.tar.gz version:1.14.6`, and
`tools/updater-verify` accepts it against the key the application pins and
refuses it when asked for `1.14.5`. The payload answers 200 with SHA-256
`85745850…`, the hash of the archive the build wrote. `/p/tura-notes` lists
`v1.14.6` as the latest release, with `TuraNotes_1.14.6_aarch64.dmg` and the
DMG's SHA-256 (`f080df20…`). The Linux feeds did not move (`1.12.22` for deb
and AppImage, `1.11.17` for rpm): they are published from the owner's Linux
machine (R8-03 on the board).

`docs/updater.md` carries the new table, with the 10/12 reading kept in one
sentence (only its macOS row differed), and the queue's *Atualização desktop*
row says the same. **The upload went to `b3sys@100.64.100.128`**, the default
of `build-local.sh` and the host `docs/runbook.md` names since the sites moved
there on 26/11 (`1.12.21`). `.loop/SCOPE.md` still names `100.64.100.125` as
the confirmed host; it is the owner's boundary file, so it is left as it is and
the question goes to the board.

## 1.14.6 - A device sync pass keeps reading pages while its request budget allows

A receiver restricted to a subfolder read one page of the server's history per
pass (RV09-01, from the review of 09/12). `Store::transfer` called `fetch_into`
once, and a page holds at most 20 publications, most of them outside the
subfolder and invisible to it. Since 1.12.27 (#154) the panel said so, *Pending*
with "Select Transfer now to continue", which made catching up a matter of
clicks: with the background transport off, 2,000 revisions outside the
subfolder asked for about a hundred.

A transfer now keeps reading after its first page while the server has more and
the pass can still afford what follows it. The controller's budget allows 48
requests a pass; a page costs one, each visible revision one more, and 21 are
kept for what a pass does after the transfer (up to 20 application receipts and
the capacity request). A page whose revisions would not fit is set aside
unread: the cursor stays where it was, and the next pass starts there. Only a
transport that counts its requests says how many are left
(`Transport::remaining`, the controller's budget); the CLI's does not, and
reads one page a transfer as before. The budget is unchanged, so a pass still
sends at most 48 transport requests.

**Measured on 10/12** against a local `notes-server` on 127.0.0.1, built from
`master`, with 2,000 notes outside `shared/` and one inside, published by one
uploader through the CLI. A fresh receiver with a credential scoped to `shared`
was driven by the application's own `Controller::run`, pass after pass, until
nothing was left unread. Before the change it took **101 passes**, 20
revisions each, about four requests a pass; after it, **4 passes** (cursor
520, 1,040, 1,560, then 2,001), 29 requests a pass with the connection check,
counted in the server's audit log. Debug builds, 17.4 s against 6.4 s of wall
time, load average 5.3 and 4.5. The server's rate limits (60 requests a minute
per credential, 120 per address) were raised in that scratch copy only:
passes run back to back reach them in seconds, and the application spaces its
passes two minutes apart. 29 requests stay under the 60 a credential may send
in a minute; two **Transfer now** clicks inside one minute come close, as an
unscoped receiver's passes already could.

**Test:** the controller test of #154 now serves one publication a page, with
40 outside the subfolder and one inside. The first pass spends one request on
the transfer's check and one on the first page, reads 25 more pages while more
than 21 requests are left, and stops at cursor 26, still *Pending* with
`more_to_receive`; the second reads the rest and leaves the note to apply.
Without the new loop the first pass stops at cursor 1 and the test fails
(`left: 1`, `right: 26`). `docs/SYNC-0.6.md` says the rule next to the bound of
48 requests.

## 1.14.5 - Recovering a deleted note's draft reports the copy even when the draft cannot be removed

1.12.25 (#156) lets the workspace save the draft of a note deleted elsewhere as
a new note. It publishes the copy first and removes the draft after it, so that
a failed publication leaves the draft for another attempt. But a removal that
failed after the copy was published also returned an error: the screen said the
save had failed, the draft stayed in the list, and a second click published a
second copy, `nota (local 2).md` (RV09-04, from the review of 09/12). Nothing
was lost, but the screen called a save that worked a failure.

`recover_missing_note_draft` now answers with a `RecoveredDraft`: the copy's
path and `draft_removed`. A failed removal is reported with the copy instead of
replacing it. The banner then says the draft was recovered as that path, that
the draft could not be removed from this device and is still listed, and that
saving it again would make a second copy; the draft stays in the list. When the
removal works, nothing changes on screen. The new strings are in English and
Portuguese.

**Tests:** `a_draft_that_cannot_be_removed_is_reported_with_its_published_copy`
makes the drafts directory read-only after the draft is written (skipped as
root, which the permission bits do not stop, as in the Arch container). The copy
is published, the answer names it with `draft_removed: false`, and the draft is
still listed. Put back the old `?` on the removal and the test fails on the
error. The banner's test, with `draft_removed: false`, fails if the component
drops the draft from the list or shows the plain "recovered" notice.

**RV09-03, recorded here as the review asked.** #156 also changed
`copy_name`: an I/O error while checking a candidate name now comes back as that
error, instead of being taken as "name taken" for 999 candidates and ending in a
misleading `AlreadyExists`. `copy_name` is shared, so the change applies to the
conflict's **Save as copy** (`ConflictChoice::SaveAsCopy` in
`crates/notes-core/src/lib.rs`) as well as to this recovery. It is an
improvement with no test of its own: reverting only that change fails nothing.
No test is added for it, because it is an I/O error reported under its own name,
not data at risk.

## 1.14.4 - Device sync tells only a receiving device that the server has more to receive

1.12.27 (#154) made a pass end in *Pending* with the reason `more_to_receive`
while the server still had pages this device had not read, so that a receiver
restricted to a subfolder stopped saying *Up to date* with notes still to come.
The reason was chosen from the queue's `unseen` flag alone, and an uploader sets
that flag too: every transfer reads one page afterwards, to keep its cursor and
see what other devices publish. So a device that only sends, in a folder where
another device also publishes, went from *Up to date* to *Pending* with "More
pages are available on the server. Select Transfer now to continue.", about
receiving on a device that applies nothing (RV09-02, from the review of
09/12). Nothing was lost; the text was wrong.

The controller now gives `more_to_receive` only in Receive mode, and an unread
page no longer keeps an uploader *Pending*: its own job, publishing, is what
decides that, as it did before 1.12.27. A receiver is unchanged, and the
receiver test of #154 passes as it was.

**Test:** `an_uploader_behind_the_server_is_not_told_to_receive` pairs two
uploaders, lets one publish 25 notes, and runs a pass on the other, which reads
the first page of 20 and is left one page behind. Without the change it fails
with the reason `Some("more_to_receive")`; with it, the reason is `None` and the
phase *Up to date*, while the queue still says a page is unread.

## 1.14.3 - The assistant reaches a provider on this machine directly, never through a proxy

The assistant accepts plain `http` only for this machine (`localhost`,
`127.0.0.1`, `::1`), because that traffic never leaves it: Ollama or LM Studio
on the same computer. A proxy breaks exactly that. reqwest 0.13 reads
`HTTP_PROXY`, `HTTPS_PROXY` and `ALL_PROXY` from the environment, and on macOS
and Windows the system proxy too, and it has no exception for loopback of its
own. The `notes-ai` client never called `.no_proxy()`, so with a proxy
configured, a question to a local model, with the notes attached to it, went to
the proxy in the clear.

**Measured, not inferred.** `crates/notes-ai/tests/loopback_proxy.rs` is a test
binary of its own, with one test, so setting the proxy variables touches no
other test's environment. It starts a fake provider and a fake proxy on
127.0.0.1, points every proxy variable at the proxy and removes `NO_PROXY`, then
lists the provider's models. Before the fix, on 10/12, the proxy received
`GET http://127.0.0.1:55239/v1/models HTTP/1.1` and, with the host written as
`localhost`, `GET http://localhost:55267/v1/models HTTP/1.1`, and the client got
the proxy's 502. After it, the proxy sees nothing and the provider answers. The
variables are only the way the test sets a proxy up; on macOS the same request
follows the system proxy: the application's build turns on reqwest's
`system-proxy` feature through `tauri-plugin-updater`'s defaults, and that
reader does not apply the system's own exception list.

`Clients::new` now takes the provider's base address and builds the client with
`.no_proxy()` when its host is loopback, by the same `is_loopback` rule that
decides where plain `http` is allowed. The OpenAI-compatible, Anthropic and
SHVIA providers pass their address in. **A remote provider is unchanged:** it
still follows the proxy the system names. Whether it should, on a company
network that inspects TLS, is a product question and is on the owner's board
with this measurement; nothing here decides it.

`docs/AI.md` says the rule under the address rule, and `docs/security.md` (1.5)
adds it to the row for notes sent to an AI provider; no rule changes, because
plain `http` was already allowed only on the grounds this restores.

## 1.14.2 - The licence check parses SPDX expressions instead of splitting them on words

`tools/third-party.py` decides whether a dependency's licence is on the
allowlist, and the gate and CI fail when one is not, so a copyleft dependency
cannot arrive unnoticed. It did that by splitting the expression on `OR`, then
each branch on `AND`, and stripping parentheses only at the ends of each piece.
A group in parentheses therefore became a branch of its own:
`(MIT OR Apache-2.0) AND GPL-3.0-only` split into `(MIT` and
`Apache-2.0) AND GPL-3.0-only`, and the first branch, `MIT`, was enough to
accept it. So was `GPL-3.0-only AND (MIT OR Apache-2.0)`. No dependency in the
lock is licensed like that today, which is why nothing failed; the check would
not have caught the first one that was.

`allowed()` now parses the expression: parentheses group, AND binds tighter than
OR, and `X WITH Y` is one term, looked up whole, which is how
`Apache-2.0 WITH LLVM-exception` was already written in the allowlist. Cargo's
old `MIT/Apache-2.0` is read as OR, as before. An expression that does not parse
(an unclosed parenthesis, a lower-case `or`, a comma, a missing licence) is
refused rather than guessed. It is about sixty lines of Python with no new
dependency.

`tools/tests/test_third_party.py` has six cases: the forbidden licence beside a
group, on either side; AND before OR; WITH as part of the term (so
`MIT WITH LLVM-exception` is refused); the slash; malformed input; and the four
expressions with parentheses that the lock holds today, the longest being
aws-lc-sys's seven-term `ISC AND (Apache-2.0 OR ISC) AND … AND (Apache-2.0 OR
ISC OR MIT-0)`. **Both ways:** against the old function the file fails four
cases and errors on a fifth (it accepts both GPL expressions and the unclosed
parentheses, and crashes on `None`); against the new one all six pass. The gate
runs it beside the notices check, and CI's `contracts` job runs it too.

**What it changed on today's lock: nothing.** 606 Rust and 58 npm packages,
43 distinct licence expressions; the old and the new function give the same
verdict on every one, and every one is accepted. `--check` passes. So ADR-114's
statement that the check accepts every licence term of aws-lc-sys stays true,
now because each group was read as a group.

## 1.14.1 - The updater page and the queue index record the macOS feed at 1.14.0

Nothing after `1.12.22` had reached an installed copy of the application: every
feed served `1.12.22` or older while `master` went through fifteen versions,
the `tura://` sign-in of `1.13.5` and the post-quantum TLS of `1.14.0` among
them. The macOS half of that is closed. `./build-local.sh --publish`, which the
owner authorised on 17/09 (`.loop/SCOPE.md`), ran from a clean worktree at
`c564349`, built, signed, notarised and stapled `1.14.0`, and published the DMG
and the macOS updater feed. This commit records what was read back; the
publication itself changed no file in the repository.

**Before building**, three things were checked and none was missing:
`tools/updater-release.py preflight` signed a probe with the updater key and
`tools/updater-verify` accepted it; the keychain holds the `Developer ID
Application` identity the build signs with; and the server's publish helper answered
`sudo -n -l … tura-publish check` without a password, so nothing could stop to
ask for one.

**The first run stopped before publishing.** Tauri's `bundle_dmg.sh` could not
detach its scratch image (`hdiutil: couldn't unmount "disk4" - Resource busy`),
with the five-minute load average at 15 from other sessions. Nothing had been uploaded.
A minute later nothing held the volume, and the script detaches a leftover
image of its own before bundling, so it was run once more, unchanged: the app
and the DMG were notarised (Apple accepted both), and the whole run took
3 min 05 s.

**Read back from outside at 18:58 UTC.** `darwin-aarch64-app.json` announces
`1.14.0`; its signature's trusted comment is
`timestamp:1796929093 file:TuraNotes.app.tar.gz version:1.14.0`, and
`tools/updater-verify` accepts it against the key the application pins. The
payload answers 200 with SHA-256 `81ce546e…`, the hash of the archive the build
produced, and has no `._` entry. `/p/tura-notes` lists `v1.14.0` as the latest
release, with `TuraNotes_1.14.0_aarch64.dmg` and the SHA-256 the build wrote
(`53f38424…`). The DMG itself was not downloaded, because the page counts
downloads; the publish step compared its hash on the server before ingesting it.

**What it unlocks** is two of the owner's acts on macOS: the updater walk from
an installed `1.12.22` to `1.14.0`, and the sign-in through the site, which
needs `1.13.5` or newer. **What it does not:** the Linux feeds stay at
`1.12.22` (`.deb` and AppImage) and `1.11.17` (`.rpm`), because
`tools/build-linux.sh --publish` runs only on Linux and that publish is the
owner's machine's.

`docs/updater.md` carries the new reading, with the 12:05 one kept below it as
the record it is, and the queue index's desktop-update row says the same. The
index is restamped at `1.14.1` after its rows were checked again: the Windows
test is still ignored, the `1.4.0` Release still has no attachment, and no
acceptance box is ticked.

## 1.14.0 - CI checks the two network clients for every Android ABI and the sync client for iOS

AWS-LC is C, and `aws-lc-sys` compiles it per target, which is the kind of
build that breaks per architecture rather than once. `android-core` checked the
application on arm64 only and the core on all four ABIs, and neither network
client was in the loop. Now `notes-sync-client` and `notes-ai` are checked for
`aarch64`, `armv7`, `i686` and `x86_64` Android. `ios-core` adds the sync
client. `notes-ai` stays out of it, with the reason beside the job: `keyring` 4
refuses to build for iOS without its `protected` feature, which is the iOS
application's keychain decision and has nothing to do with TLS. Its TLS is the
same aws-lc-rs build the sync client checks.

What this proves is limited, and the job says so: `cargo check` runs the C
compile and links nothing. A symbol missing at link time, like the
`___chkstk_darwin` that an iOS link needed `IPHONEOS_DEPLOYMENT_TARGET` for on
10/12, shows only in a real build, and no job here links for iOS, so none sets
it. `android-core` runs on every push; `ios-core` runs on a minor, every night
and on a manual run (ADR-103).

## 1.14.0 - The sync client and the assistant name aws-lc-rs for TLS and offer X25519MLKEM768 first

`rustls` 0.23.48 deprecated its *ring* provider because *ring* has no
post-quantum key exchange, and 1.12.29 kept it under `#[expect(deprecated)]`
while the owner decided. The owner answered on 10/12: move to aws-lc-rs. ADR-114
records how, and amends ADR-046, which had chosen *ring*.

Both network clients, Device sync and the AI assistant, now build their own
`rustls::ClientConfig` with aws-lc-rs named and hand it to reqwest through
`tls_backend_preconfigured`. They no longer install a process default. The two
`#[expect(deprecated)]` are gone, and so are the comments that said ADR-046 keeps
*ring*. Naming the provider matters more than choosing it. rustls keeps one
default provider per process, the first to install one wins, and our clients
installed theirs with `let _ =`, which swallows the refusal. `tauri-plugin-updater`
installs *ring* when it finds none. So which part of the application started
first decided what every connection offered, and nothing would have said so.
Installing aws-lc-rs at the top of `main` instead, the other option, would work
only for as long as that line stayed first, and no test in a client's own crate
can see a `main`.

The rest of the configuration is what reqwest 0.13.5 built for itself: the
platform's verifier (`rustls-platform-verifier` 0.7, the version reqwest already
used), the sync client's selected trust anchor added to it, TLS 1.2 and 1.3, and
`http/1.1` as the only ALPN. One difference: a trust anchor file that holds no
certificate is now refused, where reqwest silently trusted the platform alone.
The updater keeps the default it finds, now *ring*, for the feed and the update
it verifies with minisign: public files, where a post-quantum exchange has no
secret to protect. *ring* stays in the binary through the updater and through the
pairing flow's `ring::digest` and `ring::rand`, which are not TLS.

One test in each crate catches the regression nobody would see: it installs
*ring* as the process default first, as the updater does, reads the ClientHello
on a local listener with rustls' `Acceptor`, and asserts that X25519MLKEM768 is
the first group offered. Proved both ways: with the client back on the process
default, and with *ring* named, both tests fail with secp384r1 first.

Measured:

- **Lock:** five new packages, 640 to 645: `aws-lc-rs` 1.19.0 and `aws-lc-sys`
  0.47.0, and the build dependencies `cmake` 0.1.58, `fs_extra` 1.3.0 and
  `jobserver` 0.1.35. `THIRD-PARTY-NOTICES.md` is regenerated and gains the two
  that ship. Every licence term is on the allowlist, which does not change:
  `aws-lc-sys`'s `LICENSE` puts the OpenSSL-derived code under Apache-2.0, and for
  Jitter Entropy, dual BSD and GPLv2, Amazon elects BSD-3-Clause.
- **Release binary**, macOS arm64, `tauri build --no-bundle` into a fresh target
  directory each time: 14,861,952 to 15,712,816 bytes, +831 KiB or 5.7%.
- **Clean build**, the same two builds: 99 s to 104 s on the wall clock (cargo's
  own figure, 1 min 36 s to 1 min 41 s), compiling 380 crates instead of 375, at
  a load average of 9.4 to 16.5 before and 6.8 to 13.9 after. AWS-LC compiled
  with neither CMake nor NASM installed.
- **A real handshake** with `samirhv.com.br`, behind Cloudflare, on 10/12 at 15:06
  UTC: the handshake only, closed with close_notify, no request sent. *ring*
  offered secp384r1, X25519 and secp256r1 and negotiated **X25519**. aws-lc-rs
  offered X25519MLKEM768 first and negotiated **X25519MLKEM768**. Both used TLS 1.3
  with `TLS13_AES_256_GCM_SHA384`. The probe was a scratch program outside the
  repository, on this lock's `rustls`, `aws-lc-rs`, `aws-lc-sys` and `ring`, with
  the same configuration as `tls_config`.
- **Other targets, here:** the core and the sync client check for the iOS
  simulator, AWS-LC included, and clippy passes on both clients for
  `x86_64-pc-windows-gnu`. Windows with MSVC, where rustls switches on AWS-LC's
  prebuilt NASM objects, and the four Android ABIs are CI's to confirm.

The complete local gate passed 48 of 48 steps in 2 min 43 s on macOS arm64, with
867 workspace tests passing and 11 ignored, at a load average of 6.1 to 7.9. The
first run, at 5.6 to 21.1, failed only `cargo fmt` on the two new functions.

Not seen: a link and a handshake on an iPhone or an Android device.

## 1.13.6 - The gate's Windows clippy checks the application too, the only build on this Mac that is not macOS

The local gate runs clippy natively, which on this Mac means macOS, and for
`x86_64-pc-windows-gnu`, but the Windows step listed every crate except the
application. So nothing local compiled the application the way Linux and
Windows do, and 1.13.5 passed the gate with code that Linux's `-D warnings`
refuses. The step now includes `-p notes-app`; the application builds for that
target with the MinGW already required. CI is unchanged: it never ran this step, and its Linux job is what
caught the break.

Measured: with 1.13.5's `pairing.rs` the step fails and names `LinkOutcome`
and `deliver`, the two items the Linux job named; with 1.13.6's it passes.
The complete local gate passed 48 of 48 steps in 2 min 48 s, the Windows
clippy step in 8 s with the application in it (warm: the application had been
built for that target once already), at a load average of 5.3 to 10.3.

## 1.13.6 - The tura:// link check is compiled only on macOS and in tests, which turns Linux green again

The push of 1.13.5 failed one CI job, `rust (ubuntu-latest)`: clippy with
`-D warnings` found `LinkOutcome` and `deliver` never used on Linux, where only
the macOS handler and the test call them. The Release had already been
published by then. Both, and the `Mutex` import that only they need, are now
compiled on macOS and in tests, with the reason beside them: only macOS
registers the scheme. Nothing changes in what any platform does; `Waiting`
still carries the kept link everywhere, because the paste path reads it.

Measured: clippy for the application with warnings denied passes on macOS and
for `x86_64-pc-windows-gnu`, which takes the same non-macOS path as Linux, and
the pairing test passes.

## 1.13.5 - On macOS, the tura:// sign-in link brings the application back and finishes the sign-in

Signing in with the owner's site ended, on every desktop, with the browser
showing an address that starts `tura://pair` and the person copying it into the
application. On macOS the application now receives that address itself: the
browser hands it over, Tura Notes comes to the front, and the sign-in finishes
without the paste. This is R10-03b for macOS only. **Linux and Windows are
unchanged:** no scheme is registered there and the paste field stays, because a
handler there needs a single running instance and has to survive the restart
after an update, and both want a test in a Linux session before they ship.

The scheme is declared in `tauri.macos.conf.json`, so only the macOS bundle
claims `tura`, and `tauri-plugin-deep-link`, a macOS-only dependency, passes the
link to Rust. Rust does not finish the sign-in by itself, because finishing
changes the remote connection the page owns (ADR-111). It keeps the link only
while a sign-in started in this application is waiting, and only with that
sign-in's `state`; then it raises the window and tells the page `returned`, and
the page calls the same `pair_finish` the paste field calls, with no address, so
Rust uses the link it kept. One path for both. A link with no sign-in waiting, or
with another `state`, is refused with a banner that says which, nothing is
exchanged, and a wrong-state link leaves the waiting sign-in alone. The page
never receives the link, nothing logs it, and no JavaScript permission was
added, because the plugin is used from Rust. The plugin does re-emit the link to
the window as `deep-link://new-url`; the page does not listen for it, and a code
and a state are useless without the verifier. `docs/security.md` (1.3),
`PAIRING.md`, ADR-105's status and row 20 of the remote walk say so.

One test holds the rule, proven both ways: no sign-in, another or missing
state, another link, its own state, an error answer with its own state, and an
expired sign-in. Accepting any link fails it, and so does dropping the 15-minute
expiry.

Checked end to end on macOS with a debug `.app` built under its own identifier
and keychain service, so the real sign-in on this Mac was never touched, against
the fake site the pairing tests use. A link opened with no sign-in waiting was
refused. During a sign-in, a link with a wrong `state` was refused and the
sign-in kept waiting. The right link finished it: the site logged the exchange,
and the panel said "Signed in as". The same link replayed afterwards was
refused. And with the browser in front, a second sign-in's link brought the
application back to the front and finished. Neither the credential nor a code
reached the data folder or the system log. The `.app` was unregistered from
LaunchServices and deleted afterwards.

The cost, measured: on macOS the application builds 375 crates instead of 373,
the plugin and `tracing-attributes`, which the plugin's default `tracing`
features switch on; Linux (455) and Windows (378) build exactly what they did.
`Cargo.lock` gains nine packages, seven of them the `rust-ini` tree the plugin
declares for Linux and never compiled here. The release binary on macOS arm64 (`tauri build --no-bundle`: opt-level `s`,
LTO, stripped, the page embedded) goes from 14,779,280 to 14,861,952 bytes,
+81 KiB or 0.56%, which includes the few lines of page and text this version
adds. `THIRD-PARTY-NOTICES.md` is
regenerated with the nine. The complete local gate passed 48 of 48 steps in 2 min 32 s on macOS arm64,
with 865 workspace tests passing and 11 ignored, at a load average of 5.3 to
8.8 from other sessions. A first run, at 9.3 to 31.4, had failed only
`cargo fmt`, on two lines of the new test.

## 1.13.4 - The assistant says, under the question, that a note on the server was not sent

With a note of the server's open, the assistant did not receive it and answered
by asking for the text to be pasted. The only sign of why was a grey line beside
the chips, "A note on the server cannot be sent yet", which is not where anyone
looks while reading a reply. This is the first half of the owner's idea N14-01;
reading and editing a server note from the chat is the second half, and stays
open because it changes ADR-100's rule that the page supplies only the selection.

What a question carries with a server note open was read from the code before
anything was written. The note itself never goes: `current` is set only in the
local view. A selection does go, because the remote editor is the same `Editor`
and registers the same selection reader; it arrives as a `<selection>` that
names no note. The model cannot change the note, because the remote editor
registers no edit bridge and an edit is allowed only on a path listed in `sent`.
Local notes attached through the finder go as before.

So the question remembers which server note was open, and the chat prints one
of two lines under it, marked like a warning. Without a selection: the note is
on the server, was not sent, and selecting the part wanted in the editor sends
that. With one: only the selection went, and the assistant can neither read the
rest of the note nor change it. Both are in English and Portuguese. Nothing in
the request changed, and the grey line before sending stays.

Text and interface only, so no new test, per the 30/10 rule; no existing test
broke. It was checked on screen, in both languages, with the real chat, the real
remote editor and the real stylesheet under Vite, and Tauri's own `mockIPC`
standing in for the Rust side: one question without a selection, then one with
line 3 selected in the remote editor. Gate 48 of 48 in 4 min 11 s, with a load
average of 5.8 to 17.6 from other sessions on this machine.

## 1.13.3 - Five documents that had fallen behind now say what was measured on 10/12

Golden rule 4 says a document made stale by a change is fixed in the same pass.
Five were not, and the owner's board listed them as D09-06. Each was read
against what it names, on 10/12, and rewritten to that.

`.continue/README.md` said it was last reviewed on 05/11 at `1.11.27`, fifty
versions ago. Every row was checked again. The updater row carries today's
reading of the feeds. The 0.4 row records the iOS Simulator run on the branch
`backup/ios-bringup`. The Windows-intermittent, 1.4.0-attachments, AI and
remote rows say what is still true on 10/12, and the remote walk has 25 rows,
not 24. Nothing left the queue, because nothing in it was built: every row
still waits for the owner, a device or the MacBook. A new paragraph points to
the owner's board, which has set the day-to-day work since 08/10, and each row
names the board's item for the same work.

`.loop/STATUS.md` and `.loop/STATE.json` said round 7 had closed, while
`QUEUE.md` runs to round 11. Both were true and incomplete. The loop has not
been armed since 23/09. Rounds 8 to 11 were worked by sessions without it, which
is why its stop log ends at #0033, and since 08/10 the board has set the work.
`STATUS.md` now says that, with the two open and eight parked lines of
`QUEUE.md` and the parked lines that are no longer true as written. `STATE.json`
keeps the loop's own record of round 7, which its tool reads, and gains a
`note` field that says the same. No round was invented.

`docs/updater.md` carried the stamp `1.3.7` and a measurement from 08/10. It
now has the reading of 10/12, taken from outside with nothing published. The
macOS, `.deb` and AppImage feeds serve `1.12.22`, signed on 01/12. The `.rpm`
feed serves `1.11.17`, signed on 16/10: `tools/build-linux.sh` builds `.deb`
and AppImage unless told otherwise, and no publish since has asked for the rpm
(D09-05). Every signature names its version, and every payload answers 200.
The 08/10 reading stays below it as a record.

`docs/roadmap.md` said no mobile project had been generated. The Android one
has been in the repository since 1.6.11. The Apple one exists only on
`backup/ios-bringup`, where a debug build ran in the Simulator on 12/10, and
nothing has been seen on a device. `docs/ACCEPTANCE-0.4.md` blamed this
desktop's firmware (OWNER-ACTS §3) for every open row. ADR-092 moved the
milestone to the MacBook and a physical Android phone, so the rows wait for
that walk, and the page says so.

## 1.13.2 - The crash-loop test waits for its stub to write instead of betting on the 1-40 ms kill window

The other step that failed under load (D09-09) was
`test_a_writer_that_writes_and_is_killed_passes`, in
`tools/tests/test_crash_loop.py`. It runs `tools/crash-save-loop.sh` against a
stub that writes a payload and then sleeps, and the loop kills its writer after
a random 1 to 40 ms. Twenty rounds made a kill before the write rare on an idle
machine. Under load, starting the stub took longer than 40 ms in every round,
and the run failed with "never left its seed".

The case now runs a copy of the loop in which the kill waits for a marker file
that the stub writes once the payload is in place: an event, not a clock
(ADR-095), so three rounds are enough. `tools/crash-save-loop.sh` itself is
unchanged. Its random window is what lands the kill in the middle of a real
save, and the other five cases still run the loop as it is.

Measured both ways. Under the same generated load, the old case failed 9 runs of
10 and the new one 0 of 10. Without load, the new case fails against a loop that
refuses a correct writer, whether the loop stops accepting SIGKILL as how a round
ends or stops noticing that the note left its seed.

The gate passed all 48 steps in 2 min 37 s, with 864 Rust tests, while the
other sessions on this machine kept its one-minute load average between 7.3 and
20.4 (median 14.3, sampled every 15 s, on 18 cores). The first run of the same
gate, in a fresh worktree with no `node_modules`, failed only the two frontend
steps, which it could not run; its Rust and Python steps had passed under a
load of 8.5 to 26.2.

## 1.13.2 - The sync controller takes its 45 s conditions window as a value, so its long test can widen it

The local gate failed on a loaded machine, and 1.13.0 shipped at 45 of its 47
steps because of it (D09-09). One of the two steps was
`received_bytes_remain_pending_until_explicit_application`, in
`notes-sync-client`. The controller treats the network and power conditions the
app last reported as current for 45 s; after that, a pass that starts, or the
next request of a pass already running, stops as offline. The test reports the
conditions once and then runs a dozen passes over stores that fsync every write.
On its own it takes about a second here; with other sessions busy on this Mac it
took 50 to 54 s, the conditions expired in the middle, and a pass failed as
offline.

The 45 s is now `CONDITIONS_FRESH_FOR`, a value the controller is built with.
`Controller::new` still passes 45 s, so the app behaves as it did. The test
builds its controller with a window that never closes, because what it asserts
is what each pass does, not how long the passes take (ADR-095). Its `ignore` on
Windows stays: that is R7-09, a different problem.

Measured both ways. Under load generated for the purpose (18 busy loops and 36
processes looping on `F_FULLFSYNC`, load average 27 to 33), the old test failed
3 runs of 3, at 49 to 51 s, and the new one passed 3 of 3, at 56 to 59 s.
Without load, with the rule that keeps a receiver with unapplied revisions
`Pending` taken out of the controller, the new test fails at that assertion.

## 1.13.1 - A failed nightly CI run opens one GitHub issue, which closes itself once the nightly is green

The scheduled CI stayed red for days three times with nobody knowing: 16 to
22/10, 24 to 30/11 and 03 to 09/12, and each time the fix was a lockfile bump.
The owner chose a GitHub issue as the notice (S22-02, ADR-113).

A new last job of `ci.yml`, `nightly alert`, runs after every scheduled run
whatever the other jobs concluded, and calls `tools/nightly-alert.sh`, which
uses `gh` with the run's own token and no third-party action. It reads the
failed jobs of this run and of the latest finished scheduled run of
`crash.yml`. If either failed, it opens the one issue titled "Nightly CI is
failing", labelled `nightly-ci` and assigned to the repository owner so GitHub
notifies them, or comments on it when it is already open, naming each failed
job and linking its run. When both are green it comments and closes the issue.

It is the only job that declares permissions: `issues: write`, `actions: read`
to list failed jobs (matrix legs included) and find the crash run, and
`contents: read` for the checkout. The other jobs keep the repository's
read-only default. `crash.yml` does not alert on its own because `ci.yml` also
calls it on every push, and GitHub refuses to start a workflow whose nested job
asks for more permission than its caller has; its failures are reported at
06:17 with the rest.

It runs only on `schedule` and on a manual run of master that asks for it with
the new `alert` input: `report` treats the run as a nightly, and `drill` adds a
job that fails on purpose and runs Linux only. A push, a pull request, a manual
run without the input and any other branch never reach it. A drill runs the
Linux jobs only: `plan` keeps macOS and Windows for the nightly, a minor and an
ordinary manual run.

`tools/tests/test_nightly_alert.py`, in the gate and in `contracts`, runs the
script against a fake `gh` and checks its four decisions: open one labelled
issue naming the failed jobs, comment instead on a second red night, report a
red crash run while CI is green, and close the open issue on a green night while
writing nothing otherwise. Three mutations of the script (ignore the open issue,
never close, ignore the crash run) each fail it. Read against the real API
without writing (`NIGHTLY_ALERT_DRY_RUN=1`), the script named
`dependency advisories` as the failed job of the 09/12 nightly and wrote nothing
for a green run. `ARCHITECTURE.md` §14 says a red night is now announced.

The local gate passed all 48 steps on this tree, with 864 Rust tests. It carries
1.13.0's `notify` 9, and with the machine less loaded the two steps that failed
in 1.13.0's gate (the sync test's 45 s window and the crash-loop stub) passed.

## 1.13.0 - Recognize notify's MaxFilesWatch as a full inotify watch table

Reading the `notify` 9 source for ADR-112 showed that `notify` reports a full
inotify table, `ENOSPC` from `inotify_add_watch`, as `ErrorKind::MaxFilesWatch`,
and that 8.2.2 already did. `classify()` in `watch.rs` recognized only a raw
errno 28. On a Linux machine with the default `max_user_watches` and a large
workspace, the per-directory walk therefore counted every directory past the
limit as unreadable, kept calling `inotify_add_watch` for each of them instead
of stopping, and the status never showed the `sysctl` that fixes it. The test
built the raw errno by hand, which is a shape `notify` never hands over, so it
passed throughout.

`classify()` now treats `MaxFilesWatch` and the raw errno alike. The message
names the `sysctl` on Linux only: `notify` also reports `MaxFilesWatch` for the
FSEvents root budget on macOS, where no `sysctl` raises it. The test asserts
`MaxFilesWatch` first; with the old `classify()` restored it fails with
`Unsupported("OS file watch limit reached.")`. `ARCHITECTURE.md` §8 and
`ACCEPTANCE-0.1b.md` §6 said the sentence reached the UI; they now say how.
**Not verified:** a real full table. The inotify sysctls cannot be lowered from
an unprivileged session on the machines this runs on, as §6 already records.

## 1.13.0 - Move the file watcher to notify 9.0.0, with ADR-112 replacing D-12

Dependabot opened #152 on 30/11 and it waited, because D-12 had chosen
`notify` 8 over the 9 release candidate: this is the component that tells the
app a file it holds has changed underneath it, and its behaviour on FSEvents
and `ReadDirectoryChangesW` is the wrong thing to learn from a user's report.
9.0.0 has been stable since 21/11, after nine release candidates, and the owner
accepted it on 09/12 on the condition of an ADR and a CI run on Linux, macOS
and Windows before it reached master. ADR-112 replaces the `notify` half of
D-12, which now points to it; the debouncer half stands, and `watch.rs` keeps
its own 200 ms debouncer.

The update is one line of `Cargo.toml` (`"8"` to `"9"`, the same
`macos_fsevent` feature, still no default features) and three packages in
`Cargo.lock`: `notify` 9.0.0, `notify-types` 2.3.1 and a new crate,
`xxhash-rust` 0.8.21 (BSL-1.0), which notify uses only in its poll watcher.
`cargo update -p notify --precise 9.0.0` also re-pointed three unrelated edges
(`syn`, `windows-sys`, `getrandom`); they were put back as on master and the
lock checked with `cargo metadata --locked`. No line of `watch.rs` had to change
for the update: it uses `recommended_watcher`, `watch`, `Event::paths` and an
`if let` on `ErrorKind::Io`, all of which 9 keeps. Event paths now keep the
registered path instead of the FSEvents canonical one, and the root this crate
registers is already canonical, because `LocalFs` canonicalizes it on open.
What else 8 to 9 changes for this code, read from both changelogs and the 9.0.0
source, is written in ADR-112.

Measured on this Mac: the `notes-fs` tests pass against 9.0.0, and so do the
`notes-core` reconciliation tests that drive the real FSEvents watcher. The
local gate passed 45 of its 47 steps, with 785 Rust tests passing. The two that
failed fail the same way on master (`a20cb85`, `notify` 8.2.2) under the same
load, with other sessions' builds keeping the load average between 10 and 16.
`received_bytes_remain_pending_until_explicit_application` (`notes-sync-client`)
treats the conditions it sets once as stale after 45 s, and under that load it
took 50–54 s, against 2.93 s for all 47 tests of the binary in the 1.12.29 gate.
The crash-loop self-test's stub writer was killed before it wrote in all 20
rounds. Neither calls the watcher.
**Not verified:** FSEvents and `ReadDirectoryChangesW` behaviour in the
installed app. That is the owner's acceptance walk, and no acceptance line is
marked here.

## 1.12.29 - Integrate the reviewed frontend updates #157, #160, #161 and #163 by regenerating the lock

The last of the three commits of 1.12.29. #157, #160 and #161 each move one
CodeMirror package and edit neighbouring lines of `package.json` and of the
lock's root entry, so merging one makes the next conflict. The lock is
regenerated from master with `npm install` of the four versions instead.

`@codemirror/search` 6.7.3 (#157) fixes whole-word search returning a word that
runs past the end of the search range, and a cross-line `RegExpCursor` with a
filter function missing matches. Whole-word search in this editor is exactly
that combination. `@codemirror/commands` 6.11.2 (#160) fixes
`canUndoSelection` and `canRedoSelection`, which usually answered wrong; nothing
here calls them. `@codemirror/view` 6.44.2 (#161) is the larger one. 6.44.0 fixes
a selection landing in the wrong place when the editor is updated right after it
takes focus, composition getting stuck when the browser never fires
`compositionend`, wrapped lines left with wrong heights, stale height data after
DOM changes, and dropped text on iOS when a change inserts a block element.
6.44.1 fixes touch state after `touchcancel`, and 6.44.2 turns off logging that
6.44.1 shipped enabled. It deprecates `EditorView.scrollMargins` in favour of
`coveredMargins`; this code uses neither. Composition and the virtual keyboard
are what milestone 0.4 still has to see on a device, so those fixes are in the
build and not yet observed.

`@vitejs/plugin-react` 6.3.1 (#163) is a development dependency. 6.2 adds
`refreshInclude` and `refreshExclude`, 6.3 lets the React Compiler preset run
under parallel Babel, and 6.3.1 lets the refresh runtime through Vite 8.4's
`server.fs.strict: 'extended'`. It moves `@rolldown/pluginutils` from 1.0.1 to
1.1.1, the version the pull request was reviewed with. `npm install` chose
1.1.2, published since, and the lock entry was set back to 1.1.1, which both
`@vitejs/plugin-react` (`^1.1.1`) and `rolldown` (`^1.0.0`) accept.

Measured on the tree of this commit: `package.json` and `package-lock.json` equal
master plus the union of #157, #158, #160, #161 and #163, compared package by
package, plus `@tauri-apps/api` 2.13.0 and `@tauri-apps/plugin-dialog` 2.9.0 from
the commit below. `npm ci` installs it and the notices are regenerated from it.
The complete local gate passed all 47 steps in 4m21s on macOS arm64: native
and Windows Clippy with warnings denied, 864 workspace tests, fresh RustSec and
npm audits, and 455 frontend tests in 49 files under `vitest` 5.1.1 with the
production build. Its full-disk step reports SKIPPED on Darwin, as on every
macOS run, and runs in CI's `disk` job. Nothing in CI or in the gate runs the
Tauri CLI, so `tauri info` was run by hand, and `@tauri-apps/cli` 2.13.0 is
first exercised by the next minor release's build.

## 1.12.29 - Move Tauri to 2.13 in the crates and the npm packages together, as tauri-plugin-dialog 2.9.0 (#165) requires

#165 looked like a plugin patch. The whole of `tauri-plugin-dialog` 2.9.0 is
`rfd` 0.18 on `gtk` 0.19, "to be compatible with tauri 2.13", so taking it takes
Tauri 2.13: `tauri` and its runtime 2.13.0, `tauri-build`, `-codegen`, `-macros`
and `-plugin` 2.8.0, `tauri-utils` 2.11.0, `wry` 0.58.2, `tao` 0.38.0, `muda`
0.22.2, `tray-icon` 0.27.0 and `tauri-plugin-fs` 2.8.0. On Linux it brings new
bindings over the same system libraries: the GTK 3 crates from 0.18 to 0.19
(`glib`, `gio`, `cairo-rs` and `pango` 0.22), `webkit2gtk` 2 to 3, `soup3` 0.9
and `javascriptcore-rs` 2. They still link `webkit2gtk-4.1` 2.4 or newer, so the
packages' system dependencies do not change. `tauri-plugin-fs` 2.8.0 moves its
own watcher to `notify` 9, but only behind its `watch` feature, which nothing
here enables. The lock still holds `notify` 8 alone, and #152 stays a decision
of its own.

The npm side moves in the same commit. The Tauri CLI refuses to build when a
crate and its npm package differ in major or minor version, which is how 1.10.8
broke `build-local.sh` until 1.10.10, and neither CI nor the gate runs the CLI.
So `@tauri-apps/api` goes to 2.13.0 and `@tauri-apps/plugin-dialog` to 2.9.0,
neither of which Dependabot had proposed yet, beside `@tauri-apps/cli` 2.13.0
(#158). `tauri info` now lists `tauri` 2.13.0 with `@tauri-apps/api` 2.13.0 and
`tauri-plugin-dialog` 2.9.0 with `@tauri-apps/plugin-dialog` 2.9.0, and no
mismatch.

The release notes, read against this code. The CLI adds an Arch `pacman` bundle
to the `"all"` target; `tauri.conf.json` lists `deb` and `appimage` explicitly,
so no new package appears. `linux-libxdo` becomes a no-op and `muda` stops
emulating key presses for the Edit menu on Linux; that feature was never on here,
and `libxdo` was never in the lock. The app now loads at `tauri://localhost/`,
with a trailing slash, on macOS, iOS and Linux; nothing here compares that
origin. The fixes that can reach us are a crash when the main-thread dispatcher
context was dropped off the main thread, and a menu-event handler kept after its
window closed. Tauri asks for Rust 1.92 and the dialog plugin for 1.94; the
stable toolchain here is 1.100.

The two unrelated edges the commit below sets back, `cssparser-macros` to
`syn` 3 and `tempfile` to `getrandom` 0.4, return with this update and in
#165's own lock; they stay where master has them. #165's own CI built and tested this graph on Ubuntu, on rolling Arch and for the
Android core, and the local gate builds it for macOS. The window, the file
dialogs and the menus on top of the new bindings are first seen in an installed
build.

## 1.12.29 - Take the reviewed Rust updates outside Tauri: rustls 0.23.48, blake3 1.8.9, windows-sys 0.101

Dependabot opened #157 to #165 on 07/12, and none could be merged as it stood.
All nine were red on `dependency advisories`, which 1.12.23 fixed on master after
they were opened. The Rust ones and #157, #160 and #161 failed `contracts`,
because a Dependabot branch cannot regenerate `THIRD-PARTY-NOTICES.md`. #164 did
not compile. A merge from GitHub's button would also have moved master with no
version and no Release (1.11.24). They land in 1.12.29 as three commits, one per
subject, the way 1.12.22 took #144 to #151. This is the first: the three Rust
updates that do not touch Tauri.

`rustls` 0.23.48 (#164). 0.23.47 fixes a TLS 1.3 server that accepted early data
without checking that `EndOfEarlyData` ended its record, another case of
GHSA-2mjx-qc3c-rqvc. Everything here uses rustls as a client (the sync client,
the AI transport, the updater through `reqwest`), so that path is not ours, but
this is the version that carries the fix. 0.23.48 does two things that do reach
us. It reorders the *ring* provider's classical key exchange to P-384, X25519,
P-256, so our clients now offer P-384 first. And it deprecates
`rustls::crypto::ring::default_provider()`, because *ring* has no post-quantum
key exchange. With Clippy's warnings denied that is a compile error in
`notes-sync-client` and `notes-ai`, and it is why #164 was red on
`rust (ubuntu-latest)`. ADR-046 chose *ring*, and moving to aws-lc-rs would bring
a C and CMake build to every target, Android and iOS among them, so both calls
keep *ring* under `#[expect(deprecated)]` with the reason beside them. `expect`
rather than `allow`, so the build says so the day the deprecation goes away or a
change stops calling *ring*. A post-quantum provider is left as the owner's
question.

`blake3` 1.8.9 (#162) fixes out-of-bounds reads in the AVX2 and AVX-512
assembly. The extra bytes were discarded, but a read past the buffer can crash
when the next page is unmapped, and blake3 hashes the bytes of every note for
the identity inventory.

`windows-sys` 0.101 (#159) is the release in which every windows-rs crate took
one version number, 74 to 101. `windows-sys` itself was regenerated for Rust
2024 with updated linking, keeps its metadata baseline, and now asks for Rust
1.85. The workspace declares it directly for `notes-fs`: file identity through
`GetFileInformationByHandle`, the change time through
`GetFileInformationByHandleEx`, the rename that refuses to replace through
`MoveFileExW`, and the crash-test writer's
`TerminateProcess` and `WaitForSingleObject`. All of it compiles unchanged, and
Windows Clippy with warnings denied passes; a pull request's CI never builds
Windows, so that was the check. The lock gains `windows-sys` 0.101.0 and
`windows-link` 0.101.0 beside the 0.61 that the rest of the tree keeps, and
nothing else. #159's lock also moved thirteen unrelated crates, among them
`rustix`, `socket2`, `tempfile` and `muda`, from `windows-sys` 0.61.2 to 0.60.2,
and both #159 and #164 moved `cssparser-macros` to `syn` 3 and `tempfile` to
`getrandom` 0.4. None of those lines is taken, as in 1.12.22. A local
`cargo update` re-resolves those last two edges as well, so they were set back
by hand, and `cargo metadata --locked` accepts the result.

Measured on the tree of this commit: the lock's package set equals master plus
the union of #159, #162 and #164, and no edge of a package whose version did not
change moved. The notices are regenerated from it.

## 1.12.28 - pre-push refuses a push that carries two versions, regenerated from repodocs 1.20.0

`release.yml` publishes only the version `version.md` names, so a push with two
version bumps leaves the lower one with no tag and no Release. This repository
measured it three times. The third was `1.12.25` and `1.12.26`, pushed together
with `1.12.27` earlier today while three pull requests were integrated, with the
rule against it already written in `docs/versioning.md`; both were published by
hand minutes later. The hook is the fleet's, and its marker means a change made
only here would be erased by the next regeneration. So the check was made in
`samirhvbr/repodocs`, as ADR-032, released there as `1.20.0` with a test that
pushes for real against a local bare remote.

`tools/git-hooks/pre-push` is regenerated from the `1.20.0` template with the
stamp `fleet.sh` uses, `HOOK_ESCAPE_VAR="NOTES_NO_HOOK"`, and matches the
template on every other line. Besides the new refusal, the regeneration brings a
fleet change this copy had missed since 24/09 (repodocs `1.14.17`): the hook
reads `version.md` from the commit being pushed, not from the working tree. A
checkout sitting at an older version no longer refuses a correct push, and an
uncommitted bump in the tree no longer lets a duplicate through. `CLAUDE.md`,
`AGENTS.md` and `docs/versioning.md` describe the hook as it now is, and
*One version per push* records the third measurement and that the hook now
enforces the rule.

Measured: repodocs' `tools/tests/pre-push-one-version.sh`, run against this copy,
passes its seven cases: one version accepted; two commits sharing one version
accepted; two versions refused with the remote unmoved; the refusal naming each
version's last commit, and those pushes landing both; a topic branch passing
through; a duplicate still refused. The complete local gate passed all 47 steps
in 4m01s on macOS arm64, with 864 workspace tests passing. This push is the
first one the new hook checks here.

## 1.12.27 - Report pending pages in Device Sync

A scoped sync page can advance the cursor without containing any notes in the
selected subfolder. When more pages remained and there was nothing to apply
yet, the panel said Up to date. Keep the transfer pending while the saved
checkpoint has more pages and tell the user how to continue. Transfer limits
and explicit application are unchanged.

Opened as pull request #154 under 1.12.25 and renumbered to 1.12.27 when it
landed, because 1.12.25 had already shipped on master.

## 1.12.26 - Refresh quick-open results after external renames

A full reconciliation used the number of visible files to invalidate the note
picker. An unopened note renamed outside the app could leave the old name in
Ctrl+P, and unchanged attachments could trigger repeated walks. Compare the
visible note paths already collected by reconciliation with the finished path
index. An incomplete scan invalidates only when it sees an unindexed note.

Opened as pull request #155 under 1.12.24 and renumbered to 1.12.26 when it
landed, because 1.12.24 had already shipped on master.

## 1.12.25 - Recover drafts after their original notes are deleted

Restarting with a deleted note left its draft in app data, but the usual
recovery banner could not open the original. The workspace now lists drafts
with missing originals and offers to save the exact text as a new note. A
copy uses an available name and never recreates the original. A failed
publication leaves the draft available for another attempt.

Opened as pull request #156 under 1.12.23 and renumbered to 1.12.25 when it
landed, because 1.12.23 had already shipped on master.

## 1.12.24 - Audit every tracked Cargo.lock, tools/updater-verify's included

`tools/updater-verify`, the standalone program that checks updater signatures,
has its own `Cargo.lock`. `tools/audit-rust.py` audited only the workspace lock,
so that one sat through the December advisories with `serde_json` 1.0.151 and the
yanked `serde` 1.0.229, and neither CI nor the local gate said a word; 1.12.23
found it by hand. The script now asks git for every tracked `Cargo.lock` and runs
`cargo audit --deny warnings` on each, so a lock added later is covered without
anyone listing it. Each extra lock is audited from its own directory with
`--no-fetch`, reusing the advisory database the workspace audit has just fetched.

Run from there, `cargo audit` does not read the workspace's `.cargo/audit.toml`.
I checked by adding the three `serde_json` advisories to that ignore list: the
audit from the verifier's directory still reported all three. So the exemptions
written for the Tauri and `keyring` dependency trees do not quietly cover the
verifier, which has none of its own. `docs/security.md` now says so. CI runs the
same script, so the `dependency advisories` job covers the second lock from this
commit on.

Measured: the script passes on this tree, auditing 648 crates in the workspace
lock and 14 in the verifier's. With the verifier's lock put back as it was in
1.12.22, it fails and names RUSTSEC-2026-0649, -0650 and -0659 and the three
yanked `serde` crates. The complete local gate passed all 47 steps in 4m22s on
macOS arm64, `document status` included, with 854 workspace tests passing and
11 ignored. After that run the extra lock's output label changed from `== <path>`,
which reads like one of the gate's step headings, to `audit-rust: <path>`, and the
script was run again on its own and passed.

## 1.12.24 - Fix the document status check that misread two documents on macOS

`tools/doc-status.sh` reported `docs/PAIRING.md` and `docs/architecture-v1.md`
as declaring no status on every run measured on a Mac, although both declare one
in their first lines. The script runs under `set -o pipefail`, and
`head -8 | grep -q` lets `grep` exit on its first match while `head` may still be
writing. `head` then dies of SIGPIPE, exit 141, and the pipeline fails as if
nothing had matched. Whether `head` loses that race depends on timing: on macOS
those two files lost it every time, and on Linux, where CI runs the gate, the
step stayed green. So the local gate was red while the documents were correct.
The 1.12.23 gate failed on it, and so did unchanged master. `grep` now reads the
whole input and discards its output, so `head` always finishes.

The one other `| grep -q` under `pipefail` in the gate, the Windows-target check
in `tools/check.sh`, cannot fail this way: losing the race there only re-runs
`rustup target add`, which succeeds when the target is already installed.

Measured: five runs in a row pass on macOS arm64. With the status line of
`docs/PAIRING.md` removed, the check still fails and names that file.

A correction to the 1.12.23 entry, which is not rewritten: that gate ran 47 steps,
not 49, and 46 of them passed, not 48. The gate's own summary line says 47. The 49
came from counting the `== ` lines of its log, and `tools/byte-preservation.sh`
prints two such lines of its own.

## 1.12.23 - Clear the nightly advisories: serde_json 1.0.157, serde 1.0.230, pin-project-lite 0.2.19

`dependency advisories` has been red on master since the nightly of 03/12, seven
nights, with no commit of ours since 02/12. The nights tell the story: from 03/12
to 07/12 the only finding was `pin-project-lite` 0.2.17, yanked from crates.io;
on 08/12 RUSTSEC-2026-0649 and RUSTSEC-2026-0650 joined it against `serde_json`
1.0.154; on 09/12 RUSTSEC-2026-0659 did, together with the yanked `serde`,
`serde_core` and `serde_derive` 1.0.229. The three advisories are dated 06/12.
The rule in `.cargo/audit.toml` is a bump, never an ignore, so this is a bump.

`serde_json` 1.0.157 fixes all three. RUSTSEC-2026-0650 is the one that reaches
us: a value carrying the `$serde_json::private::RawValue` key bypasses the
128-level nesting limit and can overflow the stack. That key is only special
with the `raw_value` feature, which `axum` and `tauri` turn on, and
`audit_subject` in `server/notes-server/src/api.rs` parses every `POST /v1/mcp`
body into a `serde_json::Value`. So a client holding a valid credential could
crash the server process with one request; the parse happens after
authentication and rate limiting, not before. I did not reproduce it.
RUSTSEC-2026-0649 needs a `RawValue` deserialized from a `Map`, and
RUSTSEC-2026-0659 needs a map with `bool` keys; neither appears in our code.

`serde`, `serde_core` and `serde_derive` go to 1.0.230, the next release after the
yanked one. Every `pin-project-lite` from 0.2.14 to 0.2.18 is yanked too, so
0.2.19 is the only version to go to. Each crate was moved with
`cargo update -p <crate> --precise`, and the lock changes in those five entries
only, version and checksum, 20 lines. `tools/updater-verify/Cargo.lock` carried
`serde_json` 1.0.151 and the same yanked `serde`, and moves the same way; nothing
in CI audits that lock, which is why nobody saw it. `THIRD-PARTY-NOTICES.md` is
regenerated, and only the five version numbers change.

Pull requests #154, #155 and #156 were opened as 1.12.23 to 1.12.25 on 02/12.
They now need renumbering when they land.

Measured: `cargo audit` through `tools/audit-rust.py` reports the three
advisories and four yanked crates on master and nothing on this tree;
`cargo audit` in `tools/updater-verify` goes from the same findings to none, and
the verifier builds with `--locked`. The complete local gate ran 49 steps in
6m24s on macOS arm64, from a cold build in a fresh worktree. 48 passed, among
them native and Windows Clippy with warnings denied, 854 workspace tests with
none failing and 11 ignored, the fresh RustSec and npm audits, and the frontend
tests and build. The one that failed is `document status`, and it fails the same
way on unchanged master on this Mac. Under `set -o pipefail`, `head -8 | grep -q`
lets `grep` exit on its first match, `head` then dies of SIGPIPE (exit 141), and
`docs/PAIRING.md` and `docs/architecture-v1.md` read as having no status when both
declare one. It passes on Linux, where CI runs it. That fix is a subject of its
own and is not in this commit.

## 1.12.22 - Integrate the reviewed Dependabot updates #144 to #151

Dependabot opened #144 to #149 on 23/11 and #150 to #151 on 30/11, and none of
them could be merged on its own. All eight were red on the cookie advisory the
entry below fixes. #144, #145, #150 and #151 also failed `contracts`, because
`THIRD-PARTY-NOTICES.md` names every shipped version and a Dependabot branch
cannot regenerate it. #146 and #149 edit adjacent lines of `package.json` and of
the lock's root entry, so merging either one makes the other conflict. A merge
from GitHub's button would also have moved master with no version and no Release
(1.11.24). They land together here, the way 1.12.19 and 1.12.20 did.

Rust: `regex` 1.13.2 with `regex-automata` 0.4.19 and `regex-syntax` 0.8.12
(#145). Its fixes include a `BoundedBacktracker` panic, a PikeVM panic and wrong
match offsets for alternations whose branches start with the same repetition,
and regex search compiles whatever pattern the user types. Also `ignore` 0.4.35
with `globset` 0.4.22 (#150), and `blake3` 1.8.8 with `constant_time_eq` 0.6.2
(#151). #150's lock also re-pointed the `windows-sys` dependency of twelve
unrelated crates, among them `rustix`, `socket2` and `tempfile`, from 0.61.2 to
0.45, 0.52, 0.59 or 0.60. Those lines are not taken, as in 1.11.16: `ignore`
does not need them, and a pull request's CI does not build Windows.
`cargo metadata --locked` accepts the lock without them.

Frontend: `@tauri-apps/api` 2.12.5 (#144) is the only one of these that ships in
the bundle. `@tauri-apps/cli` 2.12.6 (#147), `jsdom` 31.0.1 (#148), `vite` 8.3.8
(#146) and `vitest` 5.1.1 (#149) are development dependencies; the vite/vitest
conflict is resolved by keeping both. `@tauri-apps/api` 2.12.5 no longer
publishes the `LICENSE.spdx` file that 2.12.4 had, so that text leaves the
notices, while its MIT and Apache-2.0 texts stay.

Not taken: #152, `notify` 9.0.0. It reverses D-12 in `docs/DECISIONS-0.1b.md`
and changes the FSEvents and `ReadDirectoryChangesW` backends that only macOS
and Windows can test, so it is the owner's decision, not part of a patch batch.

Measured: both manifests and both lockfiles equal master plus the union of the
eight pull requests' changes, compared package by package, minus the twelve
`windows-sys` edges. `npm ci` installs the result, and the notices are
regenerated from it. The complete local gate passed all 47 steps in 4m24s on
Linux x86-64, including native and Windows Clippy with warnings denied, 862
workspace tests, fresh RustSec and npm audits, and 451 frontend tests in 48 files
under `vitest` 5.1.1 with the production build. Nothing in CI or in the gate
runs the Tauri CLI, so `@tauri-apps/cli` 2.12.6 is first exercised by
`build-local.sh` or by a minor release's build.

## 1.12.22 - cookie 0.18.3 ends repeated private-cookie nonces after fork (RUSTSEC-2026-0594)

`dependency advisories` has been red on master since the nightly of 24/11, with
no commit of ours involved: `cargo audit` reports RUSTSEC-2026-0594
(GHSA-8wcq-xq25-7fhm), published on 23/11, against `cookie` 0.18.2. Its
`PrivateJar` drew AES-GCM nonces from `rand`'s thread-local generator, so a
process that forks without `exec` can seal the first private cookies on each
side of the fork with the same nonces. `cookie` 0.18.3 takes them from the
operating system instead. Every other job of those runs stayed green, and the
`npm audit` step of the same job had not run since then, because the Rust step
fails first.

`cookie` reaches this workspace only through `tauri`, `tauri-runtime` and `wry`,
with its default features: the `private` feature that holds `PrivateJar` is not
compiled, so nothing here could reach the affected functions. The policy is a
bump all the same, never an ignore (`.cargo/audit.toml` admits no vulnerability).
The lock moves `cookie` 0.18.2 to 0.18.3 and nothing else, since 0.18.3 keeps the
same `time` and `version_check` dependencies, and the notices are regenerated.
Measured: `tools/audit-rust.py` passes, the same database still flags master's
lock with this one advisory, and `npm audit --audit-level=high` finds no
vulnerability.

## 1.12.21 - Publish to the new web server, webs (100.64.100.128)

The sites that serve the downloads and the updater feed (samirhv.com.br, and
shvia.org with it) moved on 26/11/2026 at 22:01 from `100.64.100.125` to a new
server, `webs` (`100.64.100.128`), with the same paths, the same `b3sys` user and
the same `tura-publish` sudo rule. The default publish host in `build-local.sh`
and `tools/build-linux.sh` follows it; a saved `TURA_PUBLISH_HOST` override
needs the same change. Publishing to the old address would now fail the feed
check, since `https://samirhv.com.br` no longer reads from it. The first publish
from each machine asks to accept the new host key, ED25519
`SHA256:4N37MLsTtYwBIw9sa953PQFebnG5odKWR2xxKXm+Gh8`. The updater test fixture
and the runbook and updater pages name the new host.

## 1.12.20 - Record the measured gate step count

The completed gate printed 47 steps in 4m26s. The dependency entry's initial
count of 48 was a transcription error; it now records the measured 47. The run
passed every step, and no command or validation policy changed.

## 1.12.20 - Validate the next reviewed desktop dependency updates together

The next Dependabot round arrived after 1.12.19: Tauri 2.12.7, its build helper
2.7.6, uuid 1.29.3, rusqlite 0.43.0, user-event 14.6.13, lucide-react 1.76.0
and jest-dom 8.0.0. These are the updates actually proposed in PRs #134 through
#140. The Tauri update already includes the build helper's complete change, so
the separate build-helper PR contributes no additional lockfile delta. The
existing url 2.5.9 security fix remains in place.

The rusqlite update fixes use-after-free defects and rejects empty prepared SQL;
the bundled SQLite engine and the index/registry schemas remain unchanged.
Jest-dom 8 drops support for Vitest before version 5, while this application
already uses Vitest 5.1. Its adapter types and frontend tests are validated with
the actual installed combination. No note format, index schema, permission,
acceptance status or production configuration is changed. Third-party notices
are regenerated from the complete locked graph; advisories and the existing
project gate remain required.

The complete 47-step local gate passed: native and Windows Clippy with warnings
denied, workspace tests, fresh RustSec and npm audits, server/MCP/transport tests,
byte preservation and full-disk refusal, generated IPC types, notices/contracts,
frontend tests and production build. Existing ts-rs attribute diagnostics and
the documented advisory policy remain visible and unchanged. A semantic replay
of every source-PR delta matches both manifests and complete lockfiles exactly;
no dependency beyond those open PRs was updated. Installed-release and physical
device acceptance remain separate from these synthetic checks.

## 1.12.19 - url 2.5.9 ends the stack overflow in nested blob: origins (RUSTSEC-2026-0592)

`cargo audit` on the 1.12.19 dependency batch reported RUSTSEC-2026-0592, published on 20/11:
`Url::origin()` overflows the stack on deeply nested `blob:` URLs, and `url` 2.5.9 fixes it. The
local gate stopped at `rust advisories` on it, with nothing in the batch involved. `url` is in
the dependency graph through `ammonia`, `reqwest` and `tauri-utils`; our own code calls
`origin()` once, in a pairing test with a fixed URL. Whether a dependency calls it on a URL
somebody else chooses was not traced, so this is treated as reachable until shown otherwise. The
lock moves `url` 2.5.8 to 2.5.9 and `form_urlencoded` 1.2.2 to 1.2.3, which came with it, and
nothing else; the notices are regenerated. `cargo audit` reports no vulnerability afterwards.

## 1.12.19 - group react and react-dom in Dependabot

`react-dom` throws at start-up when its version differs from `react`'s, even by a patch:
"Incompatible React versions: The react and react-dom packages must have the exact same
version". Dependabot proposed #130 with `react` at 19.3.1 and `react-dom` left at 19.3.0, and
30 of the 47 frontend test files failed to load with that error while the 206 tests that did
load passed. A single PR per package cannot ever be mergeable when the two move together, so
the npm entry of `.github/dependabot.yml` now has a group named `react` with both packages, and
their updates arrive in one PR. Nothing else in the file changes. Whether Dependabot opens the
grouped PR is seen on its next weekly run, not before.

## 1.12.19 - refresh the reviewed Rust, frontend, and server build dependencies

Integrates the seven updates proposed in #124 through #130, open since 16/11 and not mergeable
one by one: five of them failed the `contracts` job because `THIRD-PARTY-NOTICES.md` was stale
(the notices embed every locked version, so each update changes them), and #130 failed for the
`react` and `react-dom` mismatch described in the entry above. #126 and #127 were green, and are
in the batch because a squash merge made in GitHub's interface changes the lockfile and nothing
else, so the version and the Release would not have moved (see the 1.11.24 entry).

Rust: `rusqlite` 0.41.1 to 0.42.0, which takes `libsqlite3-sys` 0.39.1 to 0.40.0, `rsqlite-vfs`
0.1.1 to 0.2.0 and `sqlite-wasm-rs` 0.5.5 to 0.6.3, and removes `hashbrown` 0.16.1 from the
lock. The lock change is the one #129 proposed, 23 lines added and 35 removed. Both
`libsqlite3-sys` versions bundle SQLite 3.54.1, compared in the registry sources, so the engine
under the rebuildable index does not change. Frontend: `@codemirror/view` 6.43.15,
`lucide-react` 1.55.0 to 1.72.0, `react` and `react-dom` together at 19.3.1, `zustand` 5.0.15 to
5.1.0 and `@testing-library/user-event` 14.6.10. Server: the builder image moves to
`rust:1.100.0-bookworm` with the digest #127 pinned; it is covered by the `server HTTPS
container` job of that PR, not by a local image build. The notices are regenerated with both
ecosystems installed.

Measured on a macOS arm64 host: lint, the frontend build, 48 test files with 451 tests, and
`npm audit` with no vulnerabilities.

## 1.12.18 - Make the path from opening a workspace to editing a note clearer

Welcome gives opening a folder priority and shows recent workspaces by name and
path. A workspace with no note selected now names the current folder and offers
file lookup or note creation where available. The save indicator appears when
there is a document status to report. Sync and recovery controls remain
available at the foot of the window.

Content search distinguishes an untouched query, a running search, cancellation,
failure and a completed search with no matches. Results show the note name,
folder, line and matching text. On narrow screens a successful selection returns
to the editor, including when the note is already active. A failed open keeps
the drawer available. Editable notes expose the existing Markdown toolbar.

Device sync reports an operation error next to the paired controls when the
connection form is closed. If a queue is created and connecting to it fails,
the panel retains the error and stops before showing a successful pairing.

The desktop trash backend now uses `trash` 5.4.0, which migrated its Linux
timestamps from `chrono` to `jiff`. Cargo still locks an optional `chrono`
adapter in `serde_with`. The local and CI audits check all workspace features
and targets before exempting that unused package's maintenance advisory.
Enabling the dependency again restores the warning.

On macOS the existing 300 ms editor tick also checks the displayed local note's
file metadata. FSEvents can take several seconds to batch changes even after
the recursive watcher is ready. The reconciler now checks native file identity
alongside size and modification time so it can recognize atomic replacements
that preserve both. In an isolated macOS run, all 21 external edits reached the
reconciler on the first tick (301–326 ms). The six dirty-buffer cases retained
the external file and the recoverable local draft.

When a file disappears during an editor tick or scan, the core keeps the
open local note's identity long enough for the UI to handle the response.
If the user typed in the meantime, the editor can persist the text as a draft.
A delayed removal does not close a reopened copy of the same note. Across
eight macOS removal trials, the draft survived reopening the service and the
original file stayed absent. After a confirmed clean close, a new file at the
same path receives a new note ID. A reopened note or a retained draft keeps
its identity.

## 1.12.17 - Keep the iOS app icon assets opaque

The eighteen iOS PNGs carried an alpha channel, including the 1024-pixel ordinary
app icon. Reuse the opaque copies prepared in the retained iOS bring-up branch:
their dimensions and every RGB component match the existing assets exactly;
only the nearly opaque alpha channel is removed. The brand guide records the
check needed after icon regeneration, which can restore that channel.

This ports only the platform icon assets. The generated Apple project, keychain,
sandbox workspace flow and Simulator observations remain unintegrated work on
`backup/ios-bringup`. No iOS build, upload or installed-device acceptance is
claimed by this asset correction.

## 1.12.16 - an exit draft no longer comes back as a recovered draft when leaving a note is cancelled

Leaving a note whose text cannot be saved writes an exit draft before the next note opens. The draft was attached to the open document as soon as it was written, so when the leave was then cancelled (the user typed while the next note loaded, or the neighbour tab was closed) the editor showed "An unsaved draft was recovered" with Restore and Discard over text that was newer than the draft, and Restore puts the draft's text over it. An exit draft is now only written; drafts kept for the other reasons are attached as before. The regression holds the next note's read, types during it and checks that the document keeps the newer text with no draft attached. It fails on the 1.12.15 store and passes now. One assertion in the desktop-close test expected the exit draft to be attached after a confirmed write; it now expects none, and no other test changed.

The review of 1.11.32 to 1.11.42 delivered its reports after those versions had landed, and the rest of this version is what it left, in separate commits. The status bar printed the bare key `error.state_unreadable`: a damaged draft already raised that code when a note was opened, and 1.11.36 made renaming, moving and deleting an entry raise it when the registry file cannot be read, but no sentence existed for it. It now has one in both languages, naming the file concerned, and its test fails on the previous catalogue. Two tests pin what 1.11.35 and 1.11.39 claimed but left loose: a result one byte over the 8 MiB limit of a note write is refused with 400 and leaves the note untouched, so loosening the check by one byte fails the test, and a save older than a recovery draft keeps that draft's banner, so replacing the retention with `null` fails the other. The documents and comments the review found out of date were corrected: the data-directory tree lists `drafts.lock` (1.11.39) and the conflict snapshot names with their UUID (1.11.40); section 4.2 says the draft version comparison only holds inside one editor session and that writing a draft replaces the previous one; the knowledge-tools guide and `openapi.json` state the 8 MiB limit for the resulting file, BOM and line endings included (1.11.35); the self-hosting guide names the restart marker and says every deploy restarts the service while the loopback check keeps failing (1.11.34); row 10 of the remote acceptance walk says how to delay the delete response (1.11.41); and three comments now describe the code: a tab switch refusing to leave when neither a flush nor a draft is confirmed (1.11.33), `list` ordering snapshots of the same second arbitrarily, and the jail test naming `open_temp` instead of `tmp_path` (1.11.37).

Two sentences of earlier entries need correcting, and this file is not rewritten. The 1.11.40 entry says the regression retained two of four discarded buffers on the previous version; that depends on the clock, and in eight reruns during the review it kept one of four seven times and two once. The 1.11.42 entry presents `notify` 8.2.2 as a patch bump, but its macOS backend is rewritten: `src/fsevent.rs` is a 785-line diff and `fsevent-sys` is replaced by `objc2-core-foundation` and `objc2-core-services` (compared in the registry sources of 8.2.0 and 8.2.2). The workspace tests pass on macOS with it, 782 in a local run on master, but watching a real workspace folder in an installed build was not exercised.

Left as it is, and open: the conflict banner still says the text is safe in a draft when the draft write failed (the tab switch and the quit still refuse to leave in that case); draft writes replace the previous draft whatever its number; `restore` refuses an archive repacked with trailing zero padding, which it accepted before 1.11.32 (simulated in review); the data-directory tree still shows a draft as two files, `<NoteId>.md` and `<NoteId>.json`, where the code writes one `<NoteId>.draft`; and `error.not_settled` has no sentence either, which was not traced to the status bar.

## 1.12.15 - keep the workspace open when closing cannot persist metadata

A failed registry write during workspace close returned an error after dropping
the native workspace. The interface kept its editor open, but later saves and
drafts failed with NoWorkspace even after storage recovered. Existing source
bytes were not lost in the reproduction.

Persist the registry before releasing the open workspace and its activity lease.
A metadata failure leaves the same workspace available for recovery and editing;
a successful retry closes it normally. The regression injects a registry storage
failure, restores storage, verifies saved bytes and drafts, and checks that the
activity lease is retained on failure and released after a successful close.

## 1.12.14 - restore received notes at a new path after deletion

A device that had applied and acknowledged a deletion could not receive a later
explicit restoration at a different path. It tried to move the already deleted
source and remained blocked on that publication.

Apply a live revision following a receipted deletion through guarded creation,
including when the restored note chooses a new path. Preserve occupied targets,
files recreated at the old path, durable application intents and receipt retries.
The core move and deletion guards remain unchanged.

Three-device regressions use the public client APIs with an in-memory transport
for deletion, saved-edit capture, explicit resolution, publication and application.
They cover both restoration paths, destination collisions, recreated old paths,
and recovery after a lost final receipt without changing identity or file time.

## 1.12.13 - require the patched ammonia sanitizer

The dependency audit reports RUSTSEC-2026-0533 against the locked ammonia
4.2.4 sanitizer. Require the patched 4.2.5 release and refresh the lockfile and
generated third-party notices so both the checked build and future dependency
resolution exclude affected versions.

The Markdown allowlist and rendering policy remain unchanged. This updates the
upstream sanitizer without claiming that the application reproduces the
advisory's affected raw-text-tag configuration.

The 108 Markdown tests, including the existing raw-HTML and XSS corpus, pass
with the patched lockfile. The dependency audit and generated-license check
also pass; upstream package metadata retains the same Rust 1.85 minimum,
dependency constraints and license texts.

## 1.12.12 - retain edits made while resolving a recovery draft

Restoring or discarding a recovery draft could replace text typed while its
native request was pending, or bring back a note after the user navigated away.
Install the response only while the requested buffer is still current. A
discard that finishes after typing clears the original draft banner and leaves
the new text and its autosave in place, retaining any later draft metadata.

CodeMirror regressions hold the native response across typing and navigation,
cover both recovery choices, and verify that newer draft metadata survives.
Installed application acceptance of this change remains pending.

## 1.12.11 - preserve edits while closing a workspace

Closing or switching a workspace used a dirty-buffer list captured before its
native close request. Typing admitted while that request was pending could be
discarded when the successful response cleared the editor.

Drain ordinary IPC and freeze input before each close attempt, then capture the
current dirty list and keep the barrier through editor and tab cleanup. A dirty
refusal releases input for the existing save confirmation and repeats the same
guard after the flush. Failed attempts release the barrier and retain the
editor; local and Remote persistence resume after the lock or a timed-out claim.
Focused editor regressions cover clean closing, closing after a flush, edits
during the drain, timeout recovery, and failure recovery. The frontend suite
passed all 432 tests, and the frontend build and lint passed on macOS.
Installed desktop acceptance remains unverified.

## 1.12.10 - preserve remote work before changing connection authority

Connection and shared keychain changes now refuse any unsent Remote editor
buffer. A clean transition drains existing IPC under the input barrier, checks
the buffer again, and retires the old editor, tabs and timers before releasing
input. Both sign-in panels apply the same guard before changing the credential.
Local saves resume after the transition barrier ends.

Rust binds remote commands to an opaque connection session while selecting the
connection under its mutex. Reconnects retain a credential fingerprint and
refuse a changed authority until it is explicitly configured. Shared alias
replacement retires a clean saved connection before the keychain changes.
ADR-111 records the transition and the recovery behavior.

The frontend suite and build passed on macOS, including manual connection,
disconnect, sign-in/out refusal and IPC drain regressions. Native app and Windows
client/server Clippy, client library tests, and sixteen loopback protocol tests
passed. The full local gate reached the existing macOS watcher failure tracked
in #114. Its other checks passed; ENOSPC is Linux-only. Earlier parallel HTTP
checks encountered intermittent DELETE timeouts, with later runs passing.
Their cause remains unproven. Installed desktop and real-keychain acceptance
remain pending.

## 1.12.9 - publish reviewed import text with its complete bytes

Saving the reviewed PDF text created an empty note first and then applied that empty file's text profile. A terminal line feed was dropped. Copying a remote note to the local workspace used the same command.

Create the note with the complete reviewed UTF-8 bytes through the existing exclusive atomic create operation. Preserve name validation, collision refusal and read-only workspace refusal. Regressions cover LF and CRLF endings, no final newline, an occupied name, and a read-only workspace.

## 1.12.8 - recover a missing co-tenant server executable despite a current stamp

A current deployment stamp could outlive a missing executable or one whose execute bits had been removed. The deploy command reported success without reinstalling it or checking service health.

Trigger the existing verified reinstall and activation flow when the executable is missing or unusable. Refuse a directory at the executable path. Fixture tests cover a current stamp after the executable is removed or loses its mode.

## 1.12.7 - finish restored server state before publishing the destination

Restore published its staging tree before writing the required audit record. When that write failed, the command returned an error but left the destination in place, blocking a retry.

Complete the permissions and restore audit record in staging before publishing the tree. The regression forces an audit open error, checks that the destination is absent, and restores a valid archive at that same path.

## 1.12.6 - keep local tabs bound to moved notes

The tree updated only the active editor after a rename or move. An inactive tab retained the old path and could open a different note if that path was reused. Reconciliation reported external moves without updating the tab list either.

Update tab paths and the active editor after a tree move and follow identity-bearing reconciliation events. Tab IDs and cursor state survive, and session persistence records the destination. Frontend regressions cover reused paths, moved folders with multiple open descendants, and external moves.

## 1.12.5 - resume receiving notes across compacted history pages

A receiver could checkpoint a page of compacted metadata, then reject its own checkpoint when the live note was on a later page. A receiver with a local receipt also rejected a live successor when its immediate predecessor had been compacted.

Accept checkpoints for metadata-only slots and follow their validated predecessors back to the local receipt. Report unfinished application while pages are still unseen. Regressions cover a 20-entry page boundary, receipt continuity, and preservation of a local edit.

## 1.12.4 - preserve edits while a remote note is renamed

A remote rename could replace keystrokes made during the request or bring back the renamed note over a different active tab. Renaming from the tree could also leave an active editor saving at the previous path.

Complete the move against the current source revision. Keep edits in the buffer and save them at the new path, preserving the normal conflict checks when the server reports newer content. Regression tests cover concurrent typing and navigation, refused moves, polling, and subsequent saves.

## 1.12.3 - check changelog versions across complete merge history

The changelog guard could reject an already published version after its commit was merged into a branch that kept a later version. Git's default path-history simplification omitted the parent carrying that version. Follow the complete merge history and include per-parent merge diffs so a version first written during conflict resolution is also recorded.

Synthetic Git histories reproduce both failures and confirm that genuinely uncommitted changelog entries are still refused. The regression suite runs from the local gate and the CI contracts job.

## 1.12.2 - update rustix for RUSTSEC-2026-0486

The scheduled dependency check began rejecting the locked rustix 1.1.4 after publication of RUSTSEC-2026-0486. Update rustix to the first patched version, 1.1.6, and regenerate the third-party notices. The dependency edges are unchanged.

The audit reproduced the advisory against the old lock and passed with the updated lock. The reviewed application calls did not establish reachability of the affected extended-attribute reads.

## 1.12.1 - verify Windows crash-test termination on the native process handle

The 1.12.0 Windows crash loop twice timed out waiting for a killed writer. At
rounds 989 and 66, Git Bash still reported the child as live while Windows
could no longer find the process by its native PID. The failure was in process
supervision and did not report a truncated note.

On Windows the crash writer's test-only supervisor now starts each writer and
terminates it through the child process handle it owns. It waits up to five
seconds for that handle to signal and verifies the requested exit code. An
early exit, including a write error or panic, still fails. The same
1,000 rounds check note completeness, the temporary-file bound, and that a
write replaced the initial seed.

On macOS, the package tests, six shell-harness regression tests, and a 50-round
randomized crash loop passed. Windows GNU Clippy passed for all targets in
the package and the supervisor's test executable linked in a cross-build.
Executing the Windows tests requires the hosted Windows runner.

## 1.12.0 - refresh indexed words after timestamp-preserving edits

A replacement with different text and the original size and modification time left the old Words result in the index. Core now combines the filesystem's native identity and status-change time with size and modification time before skipping a read. If those signals are missing or coarse, it hashes the file and keeps the parsed document and search row when the hash matches.

Derived schema 3 adds the fingerprint to existing indexes without clearing their search text or parser documents. The first incremental scan verifies legacy rows by hash. Tests cover replacements and in-place edits that preserve timestamps, migration without recreating a search row, and refusal of a newer schema. The 10,000-note macOS debug corpus measured a 212 ms unchanged pass with fingerprints and 3.292 s with them deliberately unavailable. See ADR-110 and the 0.2 acceptance document for the measurements and their scope.

## 1.11.44 - resume client pruning within the request budget

`prune-client` bounded successful compactions, but each unchanged candidate
also consumed a request. With enough unchanged notes before a prunable one,
each retry hit the server rate limit and restarted from the beginning (#94).

The command now checks at most 20 candidates per invocation and returns a
continuation bound to the queue and its acknowledged sequence. It saves only
exact matches to the server's metadata-only envelopes. If the server becomes
busy after progress, the next pass resumes at the first unchecked candidate.
The queue and receipt formats are unchanged. Repeated scans skip resolutions
whose branch payloads have already been compacted.

The loopback regression reached the production HTTP request limit on 1.11.42.
With the fix it resumes, keeps a compaction when the next fetch is rate-limited,
and rejects a cursor after the acknowledged sequence changes. The source note
bytes and application receipts are preserved.

## 1.11.43 - preserve unsaved edits before quitting the desktop app

The macOS application menu used native Quit, which could terminate Tura Notes
before its asynchronous `beforeunload` draft write completed. The window's
close control only waited for remote notes, leaving the same gap for local
edits.

The application menu now asks the main window to close. The native close
request stays held until the editor has verified a local save or draft and a
remote save or explicit confirmation. The existing input and IPC barrier
keeps the verified buffers stable until the window is destroyed. A failed
write or a newer edit keeps the window open. Termination initiated outside
the application, including the macOS Dock's Quit, is best effort.

An isolated macOS arm64 debug bundle saved the exact Markdown on Cmd+Q before
autosave. A native Close Window request with both writes blocked retained the
editor and showed the error. Retrying with only draft storage restored exited
and preserved the latest text in the draft without changing the note. Remote
confirmation was tested against a synthetic note on a loopback server stopped
before editing. Cancel kept the text in the editor, and explicit discard allowed
exit. The Windows GNU target checked the Tauri shell, and the frontend suite
covered edits arriving during close.

## 1.11.42 - refresh the reviewed Rust, frontend, and server build dependencies

Integrates the eleven updates proposed in #77 through #87. The server builder keeps the `rust:1.99.1-bookworm` tag and takes the new pinned digest. The Rust lockfile resolves `libc` 0.2.191, `uuid` 1.29.2, `ignore` 0.4.34, `notify` 8.2.2, and `flate2` 1.1.11. The frontend resolves Tauri API and CLI 2.12.4, dialog 2.8.4, Vitest 5.1.0, and jsdom 31.0.0. The aggregate lock changes match the original pull requests, including their resolved patch versions.

The Rust updates left the committed notices stale, and the two shipped Tauri npm updates also change the notices now that CI installs npm dependencies before comparing them. Regenerate the whole notice file with both ecosystems available. The batch passed 408 focused Rust tests, 379 frontend tests, lint, the frontend build, the Windows GNU cross-check, and a native TCP smoke test. A Linux arm64 container built from the pinned server image completed an offline backup and restore with the same note bytes. Installed-client acceptance and production deployment were outside these checks.

## 1.11.41 - a remote delete keeps edits made after the request starts

The remote delete contract allows a confirmation to discard edits already in an open tab. The dialog only described the server copy, and the delete response also closed the tab over any text typed while the request was pending, even if the tab had been opened after the request started.

Both menus now explain the discard in English and Brazilian Portuguese. A successful delete still closes a tab whose buffer was covered by the confirmation. A later unsent edit stays open with the existing actions to put the note back on the server or save a local copy. Responses from an earlier save or reconciliation cannot replace that recovery state, and deleting an inactive note leaves the current tab alone. Three deterministic regressions fail on the previous code. The frontend suite and lint pass on macOS.

## 1.11.40 - keep every conflict snapshot when resolutions share a timestamp

Two resolutions for the same note and side in one second wrote to the same
snapshot and sidecar paths. The later resolution replaced the only preserved
copy of the earlier one. Each snapshot now has a unique name and creates its
payload exclusively before publishing the sidecar. Existing snapshot paths
are still read from their sidecars and retention still uses file timestamps.

The regression retained only two of four discarded buffers on the previous
version. All four are recoverable with this change. The conflict, private
storage, and write protocol suites passed on macOS.

## 1.11.39 - retain drafts newer than a completed save

A save of buffer version 6 removed a recovery draft at version 7. Draft
cleanup now compares the persisted buffer version under the same app-data
lock as draft publication. A clean editor leaves an existing draft alone
when asked to flush. A recovered buffer resumes the recorded version so a
confirmed save can retire its draft. The draft format is unchanged. Offline
server backups exclude the regenerable lock and still include notes and
user-owned files with the same name.

The Rust regression and two editor regressions failed on the previous
version. Forty focused Rust tests and all 381 frontend tests passed on macOS.

## 1.11.38 - remote tabs keep edits made while a note or conflict copy is on the wire

Opening another remote note checked for unsent text before fetching the destination. Typing while that fetch was pending could still replace the only copy of the new text. Saving a remote conflict as a copy had the same window: after copying the earlier text, the response replaced edits made while it was on the wire.

A remote open now checks the active buffer again before replacing it. If the buffer is dirty, the existing unsent-edits warning explains why the switch stayed on the current note. A conflict copy replaces the buffer only while it still holds the text and conflict that the user asked to copy. Deferred responses reproduce both losses in Vitest on the previous code. The regressions and the full frontend suite and lint pass on macOS.

## 1.11.37 - keep temporary names short enough to save long filenames

An existing Markdown file with a valid 255-character ASCII name opened on
macOS but could not be saved. New files with equally long names also failed.
The temporary file added a prefix and suffix to the name and exceeded the
filesystem limit. When the filesystem refuses that temporary name, the writer
now retries with a deterministic filename digest in the same directory. It
still creates the temporary file exclusively and publishes new files without
clobbering an existing destination. Both regressions fail with `NameTooLong`
on the previous version and pass with the full `notes-fs` suite on macOS.

## 1.11.36 - refresh note identities before moving or deleting entries

When two processes opened the same workspace, a rename could miss a note ID
assigned by the other process after the first one opened the workspace. The file
moved, but reopening it assigned a new ID and no longer offered the existing
draft. Deletion had the same stale view and could omit notes from the returned
list of removed IDs. Both operations now refresh the registry under `write.lock`
before touching the filesystem. The two-service regressions reproduce both
failures on the previous version and pass with the fix on macOS, along with the
entry and link-review suites.

## 1.11.35 - API writes enforce the note size limit after preserving line endings

REST and MCP edits checked the normalized text against 8 MiB before adding the
note's original line endings, final newline and BOM. A REST replacement with
8,000,000 bytes of text could therefore write 9,000,003 bytes to a CRLF note.
The read guard then refused the note, which also blocked later guarded edits,
moves and deletion through the API.

The shared agent service checks the encoded size before writing the note or an
append receipt. REST regression coverage exercises replacement and append,
retrying a valid append on the same revision and reading back a note written
at exactly 8 MiB. Externally written notes above that limit are still refused.

## 1.11.34 - retry an interrupted co-tenant server restart

The deploy records the binary version on disk before restarting the service. A failure from systemd or the loopback health check could leave that stamp and the updated unit in place. Running the deploy again for the same version reported that there was nothing to do without retrying the service activation.

Mark a restart pending before changing the binary or systemd unit. Keep the marker until systemd applies the changes and the server passes its loopback check. The deploy can then retry without downloading a binary it already installed. The orchestration regression simulates a failed daemon reload, restart and loopback check, verifies recovery on the next run, and checks that a third run returns to the usual no-op.

## 1.11.33 - local tabs stay open when their latest edits cannot be preserved

A tab switch or close flushes the active local note, then falls back to a draft if the buffer is still dirty. The editor used to hide a failed draft write from the caller, so if both writes failed, the tab could close over the only copy of the text. The tab also replaced text entered while a draft write or the next note's read was pending.

Leaving now requires a confirmed save or a draft of the current buffer. If the draft fails, the tab stays open and the status bar shows the write error. If the buffer changes while the destination loads, the editor keeps the latest text and its autosave timer. Four Vitest regressions fail on the previous code and pass with the fix. A fifth exercises closing the neighbor while its read is pending. The full frontend suite and lint pass on macOS.

## 1.11.32 - restore verifies the backup's gzip checksum before publishing data

The tar reader stopped at the first end block and dropped the gzip decoder
before it could verify the trailer. Removing the eight-byte trailer from a
fresh server backup still let restore publish a destination. Restore now reads
the second end block written by `notes-server backup` and verifies the checksum
of the native archive's single gzip member before publishing staged data.

The regression covers a missing trailer, an altered checksum, and a clean
retry at the same destination. The server tests also exercise valid restores
with original note bytes, enrollment identity, revocations and sync history.

## 1.11.31 - enforce the workspace search result limit across parallel scans

Literal and regex search collected an entire file's hits before checking the documented 2,000-result limit. A single Markdown file with 2,001 matching lines returned 2,001 hits on 1.11.30. Several workers could overshoot further, and a poll could report completion after draining the queue but before receiving the final hits.

Each worker now checks a shared result count before allocating a hit. Polls drain the results and read completion together, and the first omitted hit marks the response truncated. The regression covers a single file, parallel files and exactly 2,000 hits. On macOS, the search suite passed and the generated 10,000-note corpus returned its first result in 3.2 ms with 2,000 hits total.

## 1.11.30 - the contracts job installs the npm packages, so the third-party notices are compared whole

`tools/third-party.py --check` reads the webview bundle's licenses from `apps/notes-app/node_modules`, and when the folder is missing it checks the Rust half, says so, and exits 0. The `contracts` job in `ci.yml` never ran `npm ci`, so on every push CI compared half of `THIRD-PARTY-NOTICES.md` while `tools/check.sh` on the owner's machine compared all of it. A stale npm half would have reached `master` green and been caught only by whoever next ran the local gate (S16-02).

The job now sets up Node 24 with the same cache key the `frontend` job uses and runs `npm ci` in `apps/notes-app` before the contracts step. The cost is one cached install on a job that already fetches full history. The comment that called the job's checks "no network" is corrected, since the install needs it. Locally `third-party.py --check` exits 0 against the committed notices, so this changes what CI can see and not what it says today. `ci-parity.py` and `action-pins.py` pass.

## 1.11.29 - rusqlite 0.41.1 brings SQLite 3.54.0 into the index, which closes RUSTSEC-2026-0459

`cargo audit` on `master` reported one vulnerability that was not there on 05/11:
RUSTSEC-2026-0459, `libsqlite3-sys` 0.38.2, "via C SQLite CVE-2026-119375" (published
30/10, medium, 6.8), patched from `libsqlite3-sys` 0.39.0. It failed the gate's `rust
advisories` step while the other 44 passed, on the 1.11.28 run, with nothing in the tree
touched by it. We are exposed in kind: `notes-index` opens `rusqlite` with `bundled`, so the C
library is compiled into every binary, and the advisory is a bug in that C code. Whether the
defect can be reached from a note's text through the queries we write was not investigated; the
fix is cheaper than the question.

`rusqlite` 0.40.2 to 0.41.1 is the release that carries it (0.41.0 bumps the bundled SQLite to
3.54.0, 0.41.1 is two small fixes). It is a minor version of a 0.x crate, so `Cargo.toml` of
`notes-index` moved from "0.40" to "0.41". The release notes were read: the entries that could
touch this code are the check of `PRAGMA` names against `pragma_list`, the backup/restore
discrepancy fix and the dropped `SQLITE_ENABLE_MEMORY_MANAGEMENT`; the rest is bindings,
virtual tables, SQLCipher and an edition bump. The lock moves two packages, `libsqlite3-sys`
0.38.2 to 0.39.1 and `rusqlite` 0.40.2 to 0.41.1, and `THIRD-PARTY-NOTICES.md` follows.

Measured: the tests of `notes-index`, `notes-core`, `notes-mcp` and `notes-server` pass, and
`cargo audit` is clean again. Not measured: an existing index database written by the older
SQLite opened by the new one in the installed app; the index is rebuildable (ADR-004) and
the code opens it as it did before, so the cost of being wrong is a reindex, not a lost note.

## 1.11.28 - the nightly crash loop ends a writer that outlives its kill, and its jobs stop at thirty minutes instead of six hours

The `crash-save-loop` runs of 05/11, 06/11, 07/11, 08/11 and 09/11 were all `cancelled`, and
nobody was told: the nightly workflow was never part of what the owner is notified about, and
the push-time `CI` run beside it was green every day. Each of the five had the Windows leg
sitting in the loop until GitHub's limit of six hours ("The job has exceeded the maximum
execution time of 6h0m0s") while the Linux, macOS and Arch legs finished in under two minutes.
The legs trace every round, so the last line of each log says where it stopped: round 3, 13, 49,
135, and 11 on the run that was read first. The Windows leg had passed fifteen nights in a row
(24/09 to 08/10) and once more on 04/11, when it took 7.5 minutes; from 05/11 it hung in every
run, at a random round, which is what a per-round fault of about one in a hundred looks like
and not a changed script (`tools/crash-save-loop.sh` had not been edited since 1.8.46).

Cost, stated and not measured: four nights of six hours is about twenty-four hours of a hosted
Windows runner, and GitHub bills a Windows minute at twice a Linux one. The account's billing
lock lifted this week; this is a plausible way to meet it again, and it is why this is not
left for the next acceptance pass.

What is not known, and the change is built around that: whether the round hangs because the
writer survived `taskkill` (so `wait` on it blocks for good) or because the writer died and
`wait` itself never returned. Both end in the same silence. So the Windows leg now writes a line
before the wait ("kill sent", then "dead, waiting for its status"), and the next hang says which.
The loop no longer waits without a limit for a writer it has killed: it polls for five seconds,
asks the platform to end it again every second, and if it is still running stops the run with
`FAIL round N: the writer (pid, winpid) was still running 5 s after the kill` and, on Windows,
the `tasklist` line for it. If the hang is the other kind, in `wait`, nothing in the script can
bound it, and the job's own limit is what catches it. That limit is the other half:
`timeout-minutes: 30` on the `crash` and `arch` jobs in `crash.yml`, when a run takes 1.5 to 8
minutes. A hang is now a red job after half an hour, not a lost night.

Proof, with what it does and does not cover. The loop's own test file gained one case: a copy
of the loop whose `stop` does nothing runs a writer that never dies, and the run must end in
seconds with that message. On the loop as it was, the same test fails (it waits for the writer
to end by itself, and the run reports eight-second writers as having exited before the kill);
on the new loop it passes, and the five existing cases and 200 rounds of the real writer still
pass on Linux, so the poll does not mistake a killed child for a living one. **Not proven:**
that this removes the Windows hang. It was not reproduced here, there is no Windows machine in
reach of this tree, and the evidence will be the next nightly, at 03:41 UTC: green, or red in
thirty minutes with a line that names the cause.

## 1.11.27 - the queue index is re-measured at 1.11.27: its stamp said 1.11.6 while the repository moved twenty versions

`.continue/README.md` said "last reviewed 08/10/2026, repository at `1.11.6`" with the
repository at 1.11.26, on the page every session is told to read first. `tools/queue-stamp.sh`
only looks when the file changes, so the date aged with no alarm (finding S22-03 on the owner
board). The rows were read against what they name, and four were wrong or stale.

What was measured today: the Linux feeds (`.deb`, AppImage) answer `1.11.25` and the macOS
feed `1.11.24`, versions only (the signatures and `/p/tura-notes` were last read on 08/10 and
the row says so); release 1.4.0 still has no attachments while 1.5.0 and 1.6.0 have fourteen each; the Windows `ignore` on
`received_bytes_remain_pending_until_explicit_application` is still in `control.rs`; and no
row of any `ACCEPTANCE-*.md` is ticked. What was corrected: the remote-folder row still
listed the 1.11.0 server deploy and the site's pull request as open, and both are done (the
PR, #7 of the site, merged on 09/10 and its routes answer; what is open is the walk through
them); the AI row now says that the owner's report of 16/10 that it works is not a tick.

Not re-measured, and therefore carried as they were: the mobile rows (they wait for a
device), the sync row's decisions, and the updater's installed-upgrade walks. A stamp that
says every row was checked means the rows that can be checked from here were, and the rows
that need the owner's hands say so in their own text.

## 1.11.26 - a 400 from the server is reported as the server refusing the request, not as invalid sync settings

When the server answers 400, the remote folder and the sync client mapped it to
`Error::Invalid`, whose sentence is "The sync settings or the saved sync state are not
valid". The status code was kept and the body's error code (`invalid_etag`,
`invalid_json`, `invalid_query`, `invalid_path`) was thrown away at that boundary, so a
save refused for its ETag read, for a day in October, as a configuration problem on the
owner's side. It was the same class as `ApplicationBlocked` with no cause (1.6.10) and
the update that failed without saying why (1.6.69).

A 400 now has a cause of its own: `Error::Rejected` in `notes-sync-client`, `SyncCause::
Rejected` in `notes-model` (the generated TypeScript type follows), and a sentence in both
languages, "The server rejected this request as malformed. Nothing was changed there; try
again, and report it if it keeps happening." `Invalid` keeps meaning what it says: this
device's configuration or saved state, the pairing's own checks included. The body's code
is still not carried to the interface, on purpose: the interface switches on typed causes
and never on a string the server chose.

One Rust test pins the mapping from the status to the interface's cause. It fails when
`400` is mapped back to `Invalid`, and passes with the change; that was run both ways.
`StatusBar.test.ts`'s list of every cause gained `rejected`, which is what makes the
test for the two languages require its sentence. The full frontend suite passes (379
tests), `tsc` is clean and the workspace checks.

Not done, and named so it is not read as done: a 400 that the server sends for a note the
client built itself is a client bug, and the new sentence tells the owner to report it but
does not say which code the server sent. If the owner reports one, carrying the code into
a log line is the next step, and it needs a place to put it that is not the sentence.

## 1.11.25 - the Markdown guide's pictures are drawn in the same commit as their entry, so its test no longer races them

The scheduled CI run of 03/11 at 14:22 UTC failed on `master` at 7349e15, in the
frontend suite, in one test and one assertion: `shows each construct with what to type
and what the preview draws` in `MarkdownGuide.test.tsx`, `expected undefined to be 'bold
text'`. The run of 04/11 at 06:30 UTC passed on the same commit, which is what a race
looks like and not what a regression does. It is the test written for 1.11.22, and the
cause was in the component, not in the machine.

`RenderedHtml`, the one place besides the preview that assigns `innerHTML`, did it in a
`useEffect`. The test waits for the title of the first entry with `findByText`, which
resolves as soon as that text is in the DOM; React runs a passive effect some time after
the commit that put the text there, so on a slow machine the test looked for
`.guide-result strong` while the box was still empty. The same gap is a real, if tiny,
defect for a person: the first paint of a guide entry could show the box with nothing in
it. The component now uses `useLayoutEffect`, which runs inside the commit, so the
picture and its entry arrive together. Nothing else about it changes, and it is still
the only code allowed to assign that string.

Measured, not argued: on the old code the guide's test file failed once in ten runs
with eight busy loops on the machine and never in ten runs on an idle one, with the same
assertion as the CI's; on the new code it passed thirty times in thirty under the same
load. Thirty clean runs after a one-in-ten failure is strong evidence and not a proof,
and the guide has no other test that reads a picture before something else has made it
wait.

One more finding, from reading the same runs: the nightly of 04/11 at 06:30 UTC ran
**every hosted job** on 7349e15 and they all passed, `server HTTPS container` (the
`rust:1.99.1` image of 1.11.24), `Android core`, `iOS simulator core`, `rust (arch,
rolling webkit2gtk)`, `rust (macos-latest)`, `rust (ubuntu-latest)` and `rust
(windows-latest)` among them. The billing lock of the GitHub account that kept them from
starting on 02/11 and 03/11 is gone, so what 1.11.24 listed as not verified is verified,
and `release.yml` should be able to publish again without `tools/release.sh` by hand:
the push of this version is its first test, and it has not run since 02/11.

## 1.11.24 - pulldown-cmark 0.13.6 ends the quadratic nested image wikilinks, and async-executor 1.14.1 replaces a yanked release

`cargo audit` on `master` reported one vulnerability and one denied warning, both new
since 1.11.23. The vulnerability is ours: RUSTSEC-2026-0433, in `pulldown-cmark` up to
0.13.5 with the wikilinks extension this application turns on. On `![[![[ ... ]]]]` every
enclosing `![[` stays open on the parser's wikilink stack and is resolved in turn, each
resolution rescanning what is inside it, so the work grows with the square of the nesting
depth while the output stays small. It is the second shape of the same extension: the one
closed in 1.11.23 multiplied the output, this one multiplies only the time.

Measured on 0.13.5 in a release build, for `![[` repeated n times and `]]` repeated n times:
2,000 levels in 4.9 ms, 5,000 in 22 ms, 10,000 in 65 ms, 20,000 in 232 ms and 40,000 in
927 ms, which is four times for every doubling. Extrapolating the curve, and that is
arithmetic and not a measurement, a one-megabyte note would take on the order of fifteen
seconds to render. The parser is the same one the preview and the guide use, so
the fix is in the one place: 0.13.6 is the release that patches it, and the lock moves by
that crate's version and checksum and nothing else.

The regression test, `nested_image_wikilinks_are_parsed_in_linear_time`, renders fifty
thousand levels and requires it to finish in three seconds. It was written first and run
against 0.13.5, where it fails after 10.2 s in a debug build (41.3 s at a hundred thousand
levels, which is why the size was brought down), and against 0.13.6, where the whole
`notes-markdown` suite of seventy-three tests finishes in 0.22 s. The bound is far enough
from both numbers that a slow machine does not trip it and the quadratic parse cannot hide
behind it.

The warning is `async-executor` 1.14.0, which its author yanked; 1.14.1 was published on
02/11. It is reached through `zbus`, `secret-service` and `keyring`, so it is the Linux
credential store's. The lock moves by that crate and nothing else. A yanked release has no
ignore-by-ID in `cargo audit`, and this repository does not ignore a vulnerability, so
this is a bump and not an exception. The notices lose two lines and gain two. With this the
whole of `cargo audit` is clean again.

## 1.11.24 - Record the eleven Dependabot merges of 02/11 and refresh the notices they left stale

On 02/11 eleven Dependabot pull requests were merged on GitHub in a row (#61, #63, #64,
#66, #68, #70, #72, #73, #74, #75, #76) and the Release stayed at 1.11.23. That is not a
fault in the merges: a Release is created from a change to `version.md`
(`.github/workflows/release.yml` on a push that touches it, or `./tools/release.sh` by hand),
and a squash merge made in GitHub's interface changes `Cargo.lock`,
`package-lock.json` and the Dockerfile and nothing else. So the default branch moved eleven
commits past the tag, `version.md` and the Release said 1.11.23, and nothing on either side
said the application was different. This entry is the record that was missing, and
`version.md` moves to 1.11.24 so that the Release says what `master` is.

What the eleven changed. Rust, in `Cargo.lock`: `tauri` 2.12.3 to 2.12.5 with `tauri-codegen`
and `tauri-macros` 2.7.3 to 2.7.4, `tauri-runtime` 2.12.1 to 2.12.2 and `tauri-runtime-wry`
2.12.1 to 2.12.3; `tauri-build` 2.7.3 to 2.7.4; `tauri-plugin-dialog` 2.8.2 to 2.8.4,
`tauri-plugin-fs` 2.7.0 to 2.7.1 and `tauri-plugin-shell` 2.4.0 to 2.6.0; `tokio` 1.53.3
to 1.54.1. Underneath them the lock moves `ico` 0.5.0 to 0.6.0 and `rfd` 0.16.0 to 0.17.2
and drops `png` 0.17.16, `sigchld` and `signal-hook`. npm, in `apps/notes-app`:
`@tauri-apps/cli` 2.12.1 to 2.12.3, `@tauri-apps/plugin-dialog` 2.8.2 to 2.8.3, `vitest`
5.0.3 to 5.0.5, `jsdom` 30.1.2 to 30.1.3 and `@testing-library/user-event` 14.6.7 to 14.6.8.
Container: the `rust` build image of `server/Dockerfile` from 1.99.0 to 1.99.1, digest
pinned as before.

What was read: the changelogs of `tauri-plugin-shell` 2.5.0 and 2.6.0 (the iOS entry point
becomes public, a `processGroup` option, `Command::kill_on_drop`) and of `tokio` 1.54.0 and
1.54.1 (a minimum Rust of 1.85, and a revert in the time code). Nothing in either names
a surface this repository calls differently.

What was measured: the whole gate, `tools/check.sh`, on `master` as merged. Forty-three of
its forty-five steps pass, which includes the frontend suite on the new `vitest`, `jsdom`
and `user-event`, every Rust test on the new `tauri` and `tokio`, and the build. The two
that fail are the ones this release exists to close: `third-party notices`, because the
merges changed the lock and nobody regenerated the file (twenty-one lines added and
twenty-four removed here), and `rust advisories`, which the next entry explains.

**Not verified:** the hosted CI jobs, which cannot start while the GitHub account is
locked for billing, so the server container on the new `rust` image, the Android core and
the other-architecture builds have not run on this tree. The installed application is
unchanged until a build is published with `tools/build-local.sh --publish`.

## 1.11.23 - tauri-plugin-updater 2.13.1 to 2.14.1, which takes the zip with three advisories out of the build

Version 2.14.1 of the plugin was published on 28/10, after its release PR was merged on
27/10, and it is the fix this repository had been waiting for: `zip` 4.6.1 (RUSTSEC-2026-0367,
0368 and 0369, fixed from 9.0.0) becomes `zip` 9.1.3. `cargo tree -i zip` per target puts
it in the Windows graph only, which is tested and not published, and in neither the
macOS nor the Linux one, before and after. With this the whole of `cargo audit` is
clean for the first time since 16/10: no vulnerability and no warning.

**It is not only a security bump.** It crosses four releases of the code that replaces
this application, and the plugin's changelog for them was read: on macOS a failed
install no longer deletes the installed app (2.13.2); `minisign-verify` 0.3, which
rejects signatures with a non-canonical Ed25519 `S` value (2.13.3, `minisign-verify`
0.2.5 to 0.3.0 in the lock); AppImage fixes on Linux, `Update::install` verifying the
package bytes before installing, and `check` resolving to `None` rather than a target error
when the release has no entry for the current target (2.14.0); `base64` 0.23 and `zip` 9
(2.14.1). The lock gains `nix`, `cfg_aliases` and `typed-path` and loses `arbitrary` and
`derive_arbitrary`; the notices change by forty-six lines added and fifty-five removed.
Nothing in this application's Rust names the error variants that changed
(`grep` for `Minisign`, `Extract` and `restore_update` finds none) and it builds and
tests unchanged.

**Not walked:** the update between two installed versions, which is the owner's row in
`docs/updater.md` and has never been ticked. This is the one change of this batch that
touches a path a person depends on, which is why it is its own commit, and why it can be
reverted alone. Dependabot's #69, which proposed 2.14.0, is thereby done.

## 1.11.23 - pulldown-cmark 0.13.5 closes an exponential blowup in wikilinks, with ctutils and tokio

On 30/10 `cargo audit` on `master` reported five vulnerabilities and one denied
warning. Three advisories were new since 22/10, and the one that matters most is ours:
RUSTSEC-2026-0414, in `pulldown-cmark` 0.13.4 with `ENABLE_WIKILINKS`, which the
renderer turns on. A wikilink with a pipe and an empty label, `[[a|]]`, leaks its
child's siblings into everything after it, so each one doubles what follows. This
application parses note text it did not write, since notes arrive from the server and
from other devices and the preview, the outline and the index all parse them, so a note
of a few kilobytes was enough to exhaust the memory of whatever renders it.

It was measured here before it was fixed. The new test renders sixteen `[[a|]]`, 112
bytes, and on 0.13.4 gets **197,204 bytes of HTML** (the advisory counts 327,676 events
for the same text); on 0.13.5, published on 21/10, it gets sixteen links. The test fails
on the vulnerable version and passes on the fixed one, and the 72 tests of the crate and
its golden fixtures are unchanged, so nothing the renderer draws for an ordinary note moved.

The other two, in the same lock-only update: `ctutils` 0.4.2 to 0.4.4 (RUSTSEC-2026-0385,
mask generation and `u128` comparisons that were not constant-time, reached through
`digest` 0.11.3; whether any of our paths depends on that property was not examined) and
`tokio` 1.53.2 to 1.53.3 (RUSTSEC-2026-0386, `AsyncFd::new` and its siblings unsound about
I/O safety). The `tokio` lines are taken from Dependabot's #62, version and checksum, since
`cargo update -p tokio` moves `windows-sys` edges in fifteen places, as it did in 1.11.16;
#62 is thereby done. The lock changes seven lines and `cargo metadata --locked` accepts it.

## 1.11.22 - Help ▸ Markdown guide shows every construct the preview understands, drawn by the preview's own renderer

Nothing in the interface told a person that `#` in front of a line is a heading, so
a new user had to find out alone. Help ▸ **Markdown guide**, and a *Markdown guide*
command in the palette, open a dialog with 27 constructs in seven sections:
headings, text, lists, links and pictures, blocks, what is specific to this
application (properties and tags), and what is *shown as typed* (HTML, formulas,
highlight, definition lists). Each has a title, a note, **what to type**, a *Copy*
button and **what you get**. A search box narrows it by title, note, syntax or section,
without regard to accents, and a link inside an example never opens anything. The words
are in English and Brazilian Portuguese.

What a construct becomes is not written beside the renderer. `notes-markdown::guide`
holds the list of examples and renders each with `render_html`, the preview's own
renderer and `ammonia`; the shell exposes it as the `markdown_guide` command, which
needs no workspace, and the frontend, which has no Markdown parser, draws the HTML
through `RenderedHtml`, added to `preview/Preview.tsx` because that file is the one
place allowed to assign `innerHTML`. The point is that a cheat sheet typed by hand
promises what the application does not do, so each line a hand-written one would get
wrong is a test: raw HTML is shown as text, `www.` alone is not a link, an address in
angle brackets is refused, a picture from the web is blocked until the workspace allows
it, and formulas, highlight and definition lists are not drawn. Another test reads both
language files and fails if an entry or a section has no words. The architecture
document gains the command and a paragraph, and its pipeline list now includes the
`[[wiki]]` links, which the code has enabled for a long time.

Twelve Rust tests, ten component tests and the three `App` tests. Six deliberate
breakages of the component (a link that navigates, a search that cares about accents,
a copy of the drawing instead of the syntax, a wrong menu event, a heading kept for an
emptied section, an Escape that does not close) each failed the test that covers it.
The dialog was looked at in a browser with the real renderer's output behind a stubbed
bridge, in English and Portuguese, wide and at 390 px, which found two defects fixed
before this commit: dimmed text in the examples, and checkboxes that took the whole line.

**Not done, on purpose:** an *Insert in the note* button. The editor can only insert
at the cursor, and a heading inserted in the middle of a line is wrong; Copy is offered
until the editor can put a block on a line of its own. **Not seen:** the application
itself. The native Help item and the real round trip of the command were not run;
row I17 of `ACCEPTANCE-0.1d.md` is the walk, and it is not ticked.

## 1.11.22 - undici 8.11.2 to 8.12.3, the test environment's HTTP client, for eight advisories

On 30/10 the `frontend advisories` step of the gate, which is `npm audit`, reported
`undici` 8.0.0 to 8.12.1 as high severity with eight advisories: an EventSource parser
that grows without bound, a Subresource Integrity bypass, a TLS certificate validation
bypass when an Agent's `tls` options are dropped, cache poisoning through cross-origin
redirects, and four more. `undici` reaches this project only through `jsdom`
(`jsdom` 30.1.2 to `undici` 8.11.2), the DOM the component tests run in. `jsdom` is a
development dependency and `npm ls --omit=dev undici` is empty, so nothing of it is in
the application's bundle or in a shipped build. `npm audit fix` changes the one package
in `package-lock.json`, three lines, and nothing else; `npm audit` then finds none, and
the frontend tests pass.

## 1.11.22 - Help ▸ About opens from the welcome screen too

The Help menu is there before any folder is open, but `App` returns `<Welcome />`
early and mounted About only in the branch that has a workspace. A click on Help ▸
About on the welcome screen set the state and drew nothing, and the dialog then
appeared by itself the next time a folder was opened, because the state was still
true. Both Help dialogs now mount in the welcome branch as well. `App.help.test.tsx`
mounts the real `App` with only the Tauri `invoke` and `listen` replaced and opens
About from the welcome screen; with the old early return it fails, which was checked.
It was found while adding the Markdown guide to the same place.

## 1.11.21 - Two frontend tests stop depending on the wall clock

The `frontend` job of CI failed on the push of 1.11.19, which touched no frontend code:
`RemoteEditor.test.tsx`, the case `keeps the offline warning mounted while typing and
retrying`, 365 of 366 passing, with the test at 1.5 s. Before that the
`refreshes quick open when its initial path index is still building` case of
`Palette.test.tsx` had failed on #56 on 13/10, when the CI server's disk was full. Both
are timing, and both are reproduced here on demand rather than guessed.

`RemoteEditor.test.tsx`: the first keystroke arms the 750 ms autosave debounce, and the
test drives `save()` itself. Left armed, the debounce fires mid-test on a slow
machine and sends the edit, and the mock it reaches is not the one the test set: a
test earlier in the file gave `remoteSave` a `mockResolvedValue`, and `clearAllMocks`
keeps implementations, so the save "worked" and took the banner away. Run alone, the
three cases did not fail even with a 900 ms stall, because the sticky implementation
only exists after the earlier test; run as the whole file with the same stall, all three
(`invalid`, `offline` and `busy`) failed with the CI's message, `expected null to be
<div class="banner warn">`. The test now freezes the autosave and resets the four
`vi.fn()` mocks after each test; with the same 900 ms stall the file passes 14 of 14.

`Palette.test.tsx`: the palette asks again 100 ms after an answer that says the index is
still building, and the test waited with `findByText`'s default 1000 ms, which is the whole
budget, first render included. A first answer made 1.2 s late fails it with the CI's
`Unable to find an element with the text: a.md`; with a 5 s wait it passes, and a passing
run waits no longer than before. No production code changed.

**Not shown:** why the CI reported only the `offline` case of the three, and whether other
tests among the 366 wait on a timer; that was not audited.

## 1.11.20 - The three unmaintained zbus crates are named in audit.toml, with the reason

`cargo audit --deny warnings` still reported three warnings of 16/10, RUSTSEC-2026-0370,
0371 and 0372: `zvariant`, `zbus_names` and `zvariant_derive` are no longer maintained
as standalone crates and were merged into `zbus` from 6.0.0. They are unmaintained, not
vulnerable, and they are ours only through `keyring` 4.2.0, `zbus-secret-service-keyring-store`,
`secret-service` 5.2.0 and `zbus` 5.19.0, the Linux Secret Service store that `notes-ai`
and `notes-app` use, so the way out is that chain moving to `zbus` 6, not something to
do here. They go into `.cargo/audit.toml` under their own heading, with that path and
the condition for deleting them, the way the earlier unmaintained crates are. A
vulnerability would not be allowed in that file, and none is: what `cargo audit` still
reports after this is the three `zip` 4.6.1 advisories, 0367, 0368 and 0369, which wait for
the updater plugin release.

## 1.11.20 - tools/third-party.py runs on the Python 3.9 that macOS ships

The `third-party notices` step of the gate failed on every run on the owner's Mac
with `TypeError: unsupported operand type(s) for |` at `def npm() -> list[dict] |
None`: Python 3.9 evaluates a function's annotations when it defines the function,
and `X | None` between types only exists from 3.10. CI runs a newer Python, so it
never showed, and until now it was worked around by putting a 3.11 first in `PATH`.
`from __future__ import annotations`, which exists since 3.7, makes the annotations
lazy and is the whole fix. Run under the Mac's own `python3` (3.9.6), `--check` passes
with `node_modules` installed and regenerating leaves no difference in the notices;
without the line the same command fails with that `TypeError`.

## 1.11.20 - The crash loop test no longer depends on a stub starting in under 40 ms

`tools/tests/test_crash_loop.py` failed in every local gate run on the owner's Mac
from 15/10 to 22/10, nine runs in all, and passed in CI and when run alone. It had
been called an intermittent. Run alone it passed, and so it did six times in a row
with the machine's CPUs saturated (the load average reached 160), so a busy
machine is not what makes it fail. What the code says is certain: the loop starts the
writer, sleeps a random 1 to 40 ms and sends SIGKILL, and the test for a writer that
exits on its own, the stub `exit 101`, expects at least one of its three rounds to
end before the kill. A stub that takes longer than that window to exit loses all
three, and then the loop prints `the note never left its seed ... 1/3 FAILED`, which is
exactly what the gate printed. A stub that sleeps 200 ms before `exit 101` reproduces it
on demand. **What is not shown** is why the stub is slow in the gate and not alone; the
guess is that starting a new script on macOS right after the build steps is slow,
and it is only a guess.

`CRASH_KILL_MS` (1 to 999, refused otherwise) fixes the delay instead of the random
window; only the tests set it, and the 1000-round loop that CI and the nightly run is
unchanged. The exit-on-its-own test uses 600 ms, and a new one runs the 200 ms stub with
900 ms and still expects the verdict. Five tests; removing the knob and removing the
validation each failed the test that covers it.

## 1.11.19 - `ammonia`, `rustls-webpki` and `webpki-root-certs` updated for three RustSec vulnerabilities

On 22/10 `cargo audit --deny warnings` on `master` reported six vulnerabilities and
three denied warnings. The CI had been red every night since 16/10 (the runs of
20, 21 and 22/10 on `b57f4e9`), and a check that is red every day is not read, which
is the failure `.cargo/audit.toml` describes in its own header: three of the six
had been fixable for days without anyone seeing them, the `ammonia` fix since
17/10, `webpki-root-certs` since 19/10 and `rustls-webpki` since 20/10. Dependabot
opens no pull request for a lock-only security update here, so none was waiting.

RUSTSEC-2026-0373, `ammonia` 4.2.3 to 4.2.4: a quoted CSS `url("")` is matched
case-sensitively, so `URL("")` escapes the URL filtering. The advisory's own example
needs `filter_style_properties` and a `style` attribute, and says the effect is a
tracking pixel, not script. This project allows `style` only on `th` and `td`, behind a
filter that keeps three exact alignment strings, and calls `filter_style_properties`
nowhere (`grep` over `crates/`, `server/` and the app's Rust finds none), so it was
not exposed; it is updated anyway, because the file's rule is that a vulnerability is
fixed and not argued away.

RUSTSEC-2026-0382 and RUSTSEC-2026-0383, `rustls-webpki` 0.103.15 to 0.103.16 and
`webpki-root-certs` 1.0.9 to 1.0.10: certificate paths through emSign intermediates
whose private keys are now public were accepted, and the second crate bundled an
emSign root. `reqwest` reaches both through `rustls`, from `notes-ai` and
`notes-sync-client`, so the AI provider calls, the device sync and the remote folder
all use them. The lock changes six lines, version and checksum of the three packages;
`cargo metadata --locked` accepts it and the notices file changes three rows.

What is left in `cargo audit` is not touched here: three RUSTSEC advisories on `zip`
4.6.1 (0367, 0368 and 0369, fixed from 9.0.0), whose fix is `tauri-plugin-updater`
2.14.1, merged upstream and not published (tauri-apps/plugins-workspace#3712); and
three unmaintained crates, `zbus_names`, `zvariant` and `zvariant_derive`, which come
from our own `keyring` 4.2.0 through its Secret Service store. `cargo tree -i zip` per
target says the `zip` is in the build graph of `x86_64-pc-windows-msvc`, through the
updater, and in neither `aarch64-apple-darwin` nor `x86_64-unknown-linux-gnu`: the
two targets that are published carry no vulnerable `zip`.

The gate ran in a clean worktree: 42 of 45 steps. `crash loop` is the known
intermittent and `rust advisories` fails on exactly the six items above. The third red,
`third-party notices`, was the gate's `python3` being the Mac's 3.9 because the 3.11
shim had been cleaned from `/tmp`: the same check run with 3.11 passes.

## 1.11.18 - tauri 2.12.2 to 2.12.3 (Dependabot #57), with the notices regenerated

#57 was the last Dependabot pull request open. It had been retargeted by Dependabot
from 2.12.2 to 2.12.3 after 1.11.16 put 2.12.2 on `master`, and it was red in two
jobs: `contracts`, because `THIRD-PARTY-NOTICES.md` was stale again, and
`dependency advisories`, because of the yanked `zip`, which has nothing to do with
it. The lock is the pull request's own, 21 lines added and 13 removed, taken
whole because its base is the same lock `master` has: `tauri` 2.12.2 to 2.12.3,
`tauri-build`, `tauri-codegen` and `tauri-macros` 2.7.1 to 2.7.3, `tauri-utils`
2.10.1 to 2.10.2, `swift-rs` 1.0.8 to 1.0.9, and one new crate,
`static_vcruntime` 3.0.0, with `strsim` as a new dependency of one of them.
`cargo metadata --locked` accepts it.

What was read, since the release notes Dependabot pastes are a `cargo audit` log and
say nothing: `tauri` 2.12.3 keeps delivering `Channel` messages after an `onmessage`
handler throws (the same fix as `@tauri-apps/api` 2.12.3, merged in 1.11.17), marks
the Swift entry points that Rust links on iOS, and fixes NSIS installers not
blocking downgrades in silent mode. `tauri-build` 2.7.3 switches back to the
`static_vcruntime` crate to fix a Windows linking problem, which is why a crate
nobody asked for appears: it is old (2021, about 1.16 million downloads, MIT or
Apache-2.0 or Zlib, one owner) and only a Windows build uses it. The notices file
changes five rows and lists neither of the two new crates.

The full gate ran in a clean worktree with Python 3.11: 44 of 45 steps passed, and
the one red is the known `crash loop` intermittent. `rust advisories` passed this time
although the lock still holds `zip` 4.6.1, because the maintainers of `zip` restored
4.6.1 and 5.1.1 on crates.io at 16:48 UTC on 16/10, after yanking every release but
the latest at 03:34; 4.6.0 and the older ones are still yanked. The updater's own fix,
`zip` 9 in `tauri-plugin-updater` 2.14.1, is merged upstream and unpublished
(tauri-apps/plugins-workspace#3712).

## 1.11.17 - The npm notices follow the Dependabot merges, and the six merges made without a version are recorded

Six Dependabot pull requests reached `master` as GitHub squash merges, which carry
no version and no changelog entry, so this is their record. #54 `@vitejs/plugin-react`
6.1.1 to 6.1.2, #58 `@tauri-apps/plugin-dialog` 2.8.1 to 2.8.2 and #60
`@codemirror/view` 6.43.13 to 6.43.14 were merged on GitHub by the owner on 15/10
at 12:23 and 12:24. #52 `@tauri-apps/api` 2.12.1 to 2.12.3, #56 `lucide-react`
1.52.0 to 1.55.0 and #59 `vite` 8.3.2 to 8.3.4 were merged on 16/10 with
`gh pr merge --squash`, one at a time, after each was green in CI: the red on #56 was
an intermittent `Palette.test.tsx` that passed on a rerun, and the red on #59 was the
CI server's Docker disk being full, which the owner has since fixed. What was read
in their release notes: `@tauri-apps/api` 2.12.3 keeps delivering Channel messages
after an `onmessage` handler throws, `lucide-react` adds icons, and `vite` 8.3.4 is
bug fixes in the dev server, the build preloads and CSS handling.

The notices file now lists the two of those that are runtime npm packages,
`@tauri-apps/api` 2.12.3 and `lucide-react` 1.55.0; `vite` and
`@vitejs/plugin-react` are development dependencies and are not in it. The other two
stale npm rows, `@codemirror/view` and `@tauri-apps/plugin-dialog`, were fixed in
1.11.16. They had been stale on `master` because the `contracts` job in CI installs
no `node_modules`, so it compares only the Rust half of the notices: only the local
gate, which does have them, saw it. Closing that gap, by installing the frontend in
that job, is not done here.

## 1.11.16 - Five Rust dependency bumps from Dependabot, landed together with the notices regenerated

Five open Dependabot pull requests, #50 `serde_json`, #51 `uuid`, #53 `tokio`, #55
`tauri-plugin-dialog` and #57 `tauri`, were each red in `contracts` for the same
reason, which was read in all five logs: `THIRD-PARTY-NOTICES.md is stale`. A
Dependabot branch cannot regenerate that file, and all five edit the same
`Cargo.lock`, so merging one makes the rest conflict. They land together, the way
1.9.17 and 1.10.35 did.

The lock changes only the version and checksum of six packages, twelve lines, taken
from the lock of the pull request that bumps each: `serde_json` 1.0.151 to 1.0.154,
`uuid` 1.26.1 to 1.28.0, `tokio` 1.53.1 to 1.53.2, `tauri-plugin-dialog` 2.8.1 to
2.8.2 with `tauri-plugin-fs` 2.6.0 to 2.7.0 (the dialog release depends on it), and
`tauri` 2.12.1 to 2.12.2. The title of #50 says 1.0.152 and its lock says 1.0.154:
Dependabot re-resolved to the newest release when it rebased and left the title.
Two things were not taken: unrelated lines in the locks of #50 and #51 (a dependency
edge `syn 3.0.5` to `2.0.119`, `getrandom 0.4.3` to `0.3.4`), and what
`cargo update -p` produces for `tokio` and `tauri`, which also moves `windows-sys`
edges in 5 and 12 places where the pull requests move none. `cargo metadata --locked`
accepts the result.

From the release notes: `tokio` 1.53.2 is fixes in `sync`, `time` and `fs` with one
revert; `uuid` 1.27 and 1.28 make the `urn:uuid:` prefix case-insensitive when
parsing, fix the ordering of V7 values and add serde adapters, and the repository
uses no V7; `tauri-plugin-dialog` 2.8.2 brings the Rust side to the JS plugin 2.8.2
that #58 put on `master` this morning.

Regenerating the notices also fixed two npm rows that were already stale on
`master` (`@codemirror/view` 6.43.14, `@tauri-apps/plugin-dialog` 2.8.2) since #60
and #58 were merged on GitHub with no version and no changelog entry, as was #54.
CI did not see it: the `contracts` job has no `node_modules`, so the notices check
compares only the Rust half. That gap is not closed here.

The full gate ran in a clean worktree with Python 3.11 (the Mac's default 3.9 cannot
run the notices script): 43 of 45 steps passed. `crash loop` is the known
intermittent. `rust advisories` fails on `zip 4.6.1: yanked`, which has nothing to do
with these bumps and fails the same on `master`: every 4.x and 5.x release of `zip`
was yanked at 03:34 UTC on 16/10 by its maintainers, who say in zip-rs/zip2#1075 it
is because of three security advisories of theirs, with more to come this month. The
only dependent here is `tauri-plugin-updater`, whose releases 2.13.1 to 2.14.0 all
require `zip ^4`, on Windows only, and Windows artifacts are not published
(ADR-024). That choice is separate and is not made here.

## 1.11.15 - ADR-109 records where the gateway's list was and what the owner changed

The unknown 1.11.14 left in ADR-109, where the gateway's chat allowlist is set, was
answered on 15/10. `php artisan config:show openai_compat` on the gateway's host
showed the four names the diagnostic had listed, and line 230 of its `.env` holds
them as `OPENAI_COMPAT_MODELS`: the reading of the code was right. The owner
replaced the list with five names (the ShvIA model, MiniMax M3 and M2.7 high-speed,
`claude-haiku-5-5@anthropic` and `deepseek-flash@deepseek`), turned the gateway's
debug switch off, and re-ran the diagnostic: `/v1/models` lists the five, and a
chat for Haiku 5.5 answers 200 through both the OpenAI and the Anthropic route.

What the entry says it did not see is written in the ADR rather than here: the
Tura screen with the five models, and an assistant conversation on one of them. It
also records one thing the gateway's debug switch taught, since it matters to
anyone running a gateway for the assistant: with it on, the text of what the
assistant sends of a note is readable in that gateway's inference log for 60 days,
masked only for personal data and secrets. Documents only; no code changed.

## 1.11.14 - ADR-109 records what the diagnostic showed of the owner's gateway

1.11.10 said the picker offers only what the gateway's chat accepts, and that the
premise was read in the gateway's source and not observed. The owner has now run
the 1.11.11 script against the production gateway, and the premise holds as
observed: `/v1/models` lists 4 of 599 profiles (`ShvIA:latest@srv1` and three of
the eight MiniMax ones), the group allowlist is open (`allowed_models: null`), the
Anthropic key is configured, and a chat for `claude-fable-5-1@anthropic` is
refused with 404 through both the OpenAI and the Anthropic route while the same
chat with `ShvIA:latest` answers 200. The picker therefore shows what the gateway
lets this key use; the 500 it showed before 1.11.10 was the catalogue.

The ADR said "not observed" in a paragraph that is now out of date, so it gets an
extension paragraph with the observation, the way earlier ADRs carry theirs, and the one
thing still unknown is written down as such: where the list is set. The code the
owner's gateway runs as read here takes it only from `OPENAI_COMPAT_MODELS`, the
owner says it is not the environment, and the effective value is one command on
the gateway (`php artisan config:show openai_compat`) whatever its origin. Also
recorded: the native chat route is not a way around it for the assistant, because
by the gateway's documentation it accepts no `messages`, `system` or client tools,
and the assistant's two edit tools need them. No code changed.

The 1.11.14 application was built and published (the macOS feed announced it at
12:27 on 15/10) from this tree before this commit existed, because the version was
already bumped in the working copy. Its code is that of 1.11.13 plus the
Dependabot merges already on `master`; what this commit adds is documents only.

## 1.11.13 - A note or folder made from inside a cloud folder keeps the folder in its path

The owner reported it from the cloud panel: choosing *New note here* on a folder opens
the box with the folder's name already in it, but highlighted as if selected, so the
first letter typed erased it and the note was made at the top of the tree instead of
inside the folder. The box is the application's one text dialog, and it selects its
starting text whenever it opens. That is right when the text is a name to replace, as in a
rename, and wrong when it is the start of what is being typed, which is what a folder's
path is here.

`askText` now takes `caret`: `"select"`, the default, leaves every existing box as it was
(rename, move, the workspace name), and `"end"` puts the cursor after the text. The cloud
panel's *New note here* and *New folder here* ask for `"end"`. The local explorer was not
affected: its new-note and new-folder boxes start empty. Tests pin the cursor in the dialog
(collapsed at the end, typing completes the text), the two cloud menu entries asking for
it, and the cloud rename still asking for the selection. Acceptance row 25 in
`ACCEPTANCE-remote.md` is the walk for it; it is the owner's, like the others.

## 1.11.12 - rustls 0.23.45 to 0.23.46, the release that fixes four advisories published today

Four RUSTSEC advisories on `rustls` appeared in the database this morning
(RUSTSEC-2026-0346 to 0349, all fixed in 0.23.46) and `cargo audit --deny warnings`, which
the gate and CI both run, started failing on a tree nobody had touched: a Brotli
certificate-decompression allocation of up to 1 GiB before the peer is authenticated, data
buffered to the outer server after an ECH rejection, `Debug` of client session values
exposing TLS secrets, and an unauthenticated ServerHello that can downgrade later
connections to classical key exchange. The severities are low (3.7 for the one the
database prints in full), and the application reaches `rustls` through `reqwest` for the
provider, server and update calls only, but the gate is a control and a red one is fixed,
not waived.

`cargo update -p rustls --precise 0.23.46` moves the one package; `THIRD-PARTY-NOTICES.md`
is regenerated for the new version. Nothing else changes.

## 1.11.11 - A script that records what a SHVIA gateway answers, for when the model list is not the expected one

After 1.11.10 the owner's picker offers 4 models where the catalogue held 577, and
the owner, who uses the same gateway from other applications without trouble, asked
for a log to analyze. There was none to give: the assistant shows a sentence and
keeps nothing of what the gateway said.

`tools/shvia-diagnose.py` asks the gateway what the assistant asks, in the same
order, and writes it down: `GET /api/auth/me` (only `allowed_models` and
`configured_providers`), the catalogue, `GET /v1/models` with its names, the two
compared, and a chat of about ten tokens with the model in question through the
OpenAI route, with a model `/v1/models` lists as a control, and through the
Anthropic route that Claude Code speaks. Each call carries its status and the
gateway's `X-Request-Id`, which is what its audit log can be searched for.
`--no-chat` stops after the lists and bills nothing.

The key is read without echo, or from `SHVIA_KEY`, and goes only in a header: not
on the screen, not in the log, not in a URL, and a redirect is not followed with
it. Five tests against a gateway on loopback check the content of the log, that the
key and the email `/api/auth/me` carries are in neither the log nor the output,
that no chat is sent with `--no-chat`, that a redirect is not followed, and that
an address with a path or plain http to another host is refused before any
request. Three mutations (the key written to the log, `--no-chat` ignored, redirects
followed) each failed the test that covers it; the third was not caught at first,
which is why the redirect test exists.

**What it does not do:** it was run only against that fake gateway, never against
the owner's, and it says what the gateway answered, not why. It is the record, and
reading it is the next step.

## 1.11.10 - The SHVIA picker offers only the models the gateway's chat accepts

The owner picked *Anthropic · Claude Fable 5.1* from the list 1.11.6 loads and the
assistant answered *The provider said: The model “claude-fable-5-1@anthropic”
does not exist or is not available*. The same screen's **Test** said *It works:
577 models available*, and the SHVIA app itself used that model, so the model
existed and the key worked. What was wrong was the list.

The gateway has two. `GET /api/v1/profiles` is every profile the account can see,
and it is what 1.11.6 offered. `POST /v1/chat/completions` sits behind a second,
global allowlist (`OPENAI_COMPAT_MODELS`), and `GET /v1/models` is that list;
anything outside it is answered with 404 and exactly the sentence above. ADR-107
assumed they were one list and it never ran against a real gateway (A15 is still
open), which is how the picker came to offer what chat refuses. The cause is read
in the gateway's source and is consistent with what the owner saw; the value of
that allowlist in production, and what `/v1/models` returns for the owner's key,
were **not observed**. If the refused model turns out to be in that list, this
does not explain the error.

`catalog()` now asks both and offers the intersection. An infrastructure left with
nothing goes, a default left with nothing is dropped, and the models left out are
counted (`not_for_chat`, one new field of `AiCatalog`) so the screen says *the
gateway lists 574 more that its chat does not accept* or, when it is all of them,
that none is available, instead of an empty list that looks like a failed load. A
saved model the chat does not accept is cleared when the list loads, with a
sentence, because the selector showed *Choose a model…* over it and saving would
have kept it. **Test** now counts what chat can use. ADR-109 records it.

Five new Rust tests and three on the screen; each of five mutations (list not
narrowed, default kept, count dropped, stale model kept, the "none" sentence
removed) failed the test that covers it, and the files then hashed identical.
**What this does not do:** it does not make a Claude model available. If the
gateway's allowlist leaves Anthropic out, the picker will now say so, and the way
to get it is `claude-fable-5-1@anthropic` in `OPENAI_COMPAT_MODELS` in the
gateway's own `.env`: its administrator's decision, since an empty list would
expose every paid provider's house keys to any holder of an API key. The fix
reaches the owner by updating.

## 1.11.9 - A note can be deleted from the server's tree, the way it can be renamed

The owner could not delete a note from the server: the tree's row menu offered
*Rename or move on the server* and nothing else. Delete existed, but only in the
`⋮` menu of a note that was already open, so removing one meant opening it first,
which is the door the owner did not expect to need.

The row now has **Delete from the server**, below a separator and in the
destructive style, and it asks first with the sentence the note's own menu has
(`confirmRemoteDelete`, one function for both doors). A note that is not open is
deleted at the revision the listing showed, so one somebody changed meanwhile is
refused by the server and not removed unseen; a listing from an older server with
no revision asks the note for it. A note that is already gone counts as done,
because the row on screen is a ghost the next refresh removes and reporting it as
a failure would ask the person to delete something that no longer exists. A note
that is open goes through `remove()` at the tag it was saved at, text not yet sent
included: the question just asked was about exactly that, and it is the one case
where the buffer is deliberately not the last copy.

One sentence was wrong for this place. A refused stale tag arrives as the
`conflict` cause, which was worded for device sync ("review the conflicts");
here it means the note changed after the list on screen was loaded. It now says
that, says nothing was changed, and refreshes the list, because the tag a second
try must carry is only in a fresh list. Rename uses the same reporter, so it
stops telling a person to review conflicts that do not exist.

Nine tests (five on the store, four on the tree) pin it, and each of five
mutations was applied in turn and failed the test that covers it: `not_found` no
longer counting as done, the question removed, the refresh removed, an open note
deleted by path instead of through `remove()`, and the old `conflict` wording
back. The three files then hashed identical to what they were. **Not proven:** a
delete against a real server; `ACCEPTANCE-remote.md` row 10 now says what to try
(the question, the cancel, the open note, a note changed after the list loaded)
and is not ticked. The fix reaches the owner only by updating: 1.11.6 is
installed, and the feed serves 1.11.8.

## 1.11.8 - ammonia 4.2.0 to 4.2.3, the release that fixes RUSTSEC-2021-0157

The previous entry removed the first reason `cargo audit --deny warnings` was red.
The audit then said something different: **`1 vulnerability found`**, in `ammonia`,
the HTML sanitizer every note's preview goes through. A vulnerability and not an
unmaintained warning, which is the category `.cargo/audit.toml` says is never
ignored: it is fixed or the dependency goes.

It came in a *later* update of the advisory database than the first (the earlier
audit loaded 1299 advisories and saw only `unsafe-libyaml`; this one loaded 1307):
the advisory file carries the date 2021-10-10, but the RustSec commit that added it ("Assigned
RUSTSEC-2021-0157 to ammonia…") is dated 18:01 on 12/10, and the patched ranges it
states, `>= 4.2.3` and `>= 4.1.7, < 4.2.0`, make `4.2.0` through `4.2.2` affected
— `Cargo.lock` had `4.2.0`. Both patched releases were published the day before,
11/10. What the advisory looked like before that, I do not know.

**Whether the project was exposed was read, not assumed.** The advisory is exact
about it: *vulnerable if, and only if, the `style` attribute is allowed and
`filter_style_properties` is used.* The project allows `style`, on `th` and `td`
only, and behind its own filter that keeps the three exact alignment strings and
drops everything else (with `fixtures/xss/style-injection.md` as its test). It never
calls `filter_style_properties`: the name does not appear in the crate. So the
note's preview was not exposed, and this is hygiene and policy rather than the
closing of a hole. That is worth saying plainly because the word *vulnerability*
invites a worse reading.

`cargo update -p ammonia --precise 4.2.3`, the patched release, published the day
before. The lock moves two lines (version and checksum) and nothing else. The
sanitizer's own tests pass, including the one that renders every one of the 22 XSS
fixtures and compares the bytes to a golden file, which is the test a sanitizer
upgrade can actually fail. `THIRD-PARTY-NOTICES.md` changes only the version.

## 1.11.8 - the front matter parser is serde_norway, a drop-in the audit accepts

RustSec published RUSTSEC-2024-0449 on 12/10, after the 07:06 nightly run (its
commits are dated 11:18 and 13:18): the repository of `unsafe-libyaml` was archived. `serde_yaml_ng`, which reads the front matter of
every note, depends on it, so `cargo audit --deny warnings` failed in the local
gate and in CI's `dependency advisories` job. The nightly run at 07:06 had still
passed, which is what bounds the time of the advisory from below. The owner chose
to swap the parser for a fork. This entry is what it took to know the fork was safe to
swap to, because the answer was less obvious than the question.

**The first plan was wrong, and the numbers said so.** The note that proposed this,
earlier the same day, called the fork a *maintained* one. `serde_norway` and its `unsafe-libyaml-norway` were last
released in December 2024 and are the same c2rust translation, so they pass the
audit only because nobody has filed against them. The crate that is actually
alive is `serde-saphyr` (1.3.0, 16/09/2026, safe Rust), which the advisory itself
names. So there were two candidates, and neither was obviously the answer.

**Measured, not assumed.** The crate's own `front_matter` was copied verbatim into
a scratch program with only the parser calls swapped, and run over 79 inputs. The
fork is identical to the current parser on **79 of 79**. `serde-saphyr` is
identical on 57, and the 22 that differ are not cosmetic: `.inf`, `.nan` and a null
or complex key turn the *whole* front matter into "invalid YAML" where today the
odd key is skipped; `0777` becomes `777.0` and `1_000` becomes `1000`; properties
come back alphabetical; `yes` and `on` become booleans. So it is not a swap, and
`ADR-108` records it as a migration that needs the owner's answers.

**Hostile input was run somewhere it could not hurt anything.** Front matter is
untrusted, so a billion-laughs document, 2000-deep nesting and 6000 aliases ran
against all three in a container on the CI server with no network, 1 GiB of
memory, one CPU and a 2 MiB stack. None crashed, hung or ran out of memory; each
refused the bomb (65–95 ms for the libyaml pair, 430–620 ms for `serde-saphyr`).
Two of my five hostile cases (deep block nesting and many keys) exceed 64 KiB and
were turned away by the project's own guard before any parser ran, so they tested
the guard and not the parsers; they are not counted.

**What was missing is now there.** Nothing tested how a value that is not text
becomes a property — the part a parser swap changes silently, because it is the
parser's own emitter that writes it. `knowledge.rs` gains nine tests: every scalar
kind, text that must stay as written, non-finite numbers, key order, skipped keys,
non-text titles, tag forms, the error names, and the hostile inputs on the 2 MiB
stack a worker thread has. They pass on the old parser and on the new one, and
each of the differences measured above corresponds to one of them.

The swap itself is a change of name in `Cargo.toml` and two call sites. The
`Cargo.lock` diff is the four packages involved, 17 lines, and nothing else.
`THIRD-PARTY-NOTICES.md` is regenerated (the generator needs Python 3.10, which the
author's machine lacks, so it ran from a temporary copy with one added import; its
`--check` exits 0 on the file and 1 on a tampered one).

**What this does not do.** It is a lateral move: the new parser is the same unsafe
code, last released ten months ago. It moves CI off red without changing a
behaviour, and the migration to safe Rust is an open decision, not a scheduled one.
**CI is still red after this commit alone**, for a different reason found by the
same audit — see the next entry.

**Two mistakes on the way, both worth the line.** The hostile run first printed
`exit 101` for all thirty combinations, the baseline included, which meant the
fault was in the experiment: the Mac's `tar` had packed the `._*` AppleDouble
companions into the archive, GNU `tar` on the server extracted them as files, and
my driver read them as notes. It is the defect of `1.7.3`, which this repository
documents, made again by the person who wrote that entry. And a `$?` taken after a
`| tail` measured `tail`, not the check, so the first "exit 0" proved nothing; the
real one is above.

## 1.11.7 - installing an update no longer throws away a remote note's unsent text

Found while updating a status board, not reported from use: reading what
`install()` actually checks before it restarts the process, to answer *what is
still open*. It closes the **local** workspace through its own flow and looks at
nothing else. No file of the updater — `updater.ts`, `Updater.tsx`, `updater.rs` —
mentions a note of the server's folder.

That matters because of where a remote note's text lives. A local note is on disk
and the workspace's close flow knows about its unsaved buffer. A remote note's
buffer is the **only** copy until the server takes it (ADR-099), in a store the
workspace flow cannot see. The thing that does protect it is the window's close
guard in `App.tsx`, which saves, then asks. A restart is not a window close:
Tauri's `AppHandle::restart()` raises the application's *exit* events, which is
all its 2.12 source says it does. So an update could restart over unsent text
with no question at all. Edits to a remote note were failing to save through the
production proxy until `1.10.21`, which made unsent text more likely than usual,
not less.

**Read in the source, not observed.** That the restart skips the window guard is
a reading of the code and the doc comment, and has not been seen on an installed
build; the claim is labelled that way in `docs/updater.md` and is the row an
installed acceptance settles.

`install()` now looks at the open remote note **first**, before anything is
closed: if it holds text the server does not have, it tries to send it, and if the
note is still unsent — server unreachable, save refused, changed on the server
meanwhile — it stops with a new phase, `remoteUnsent`, and a sentence that names
the way out. Nothing is installed and the workspace is left open; stopping before
the workspace closes is the point, because refusing after would mean putting back
a workspace for an installation that never began.

**And it looks again after the barrier is held.** The first look finds the note
clean; closing the workspace and waiting for the calls in flight take real time
(the drain can wait up to five seconds), and a key typed in that gap is text the
restart would discard. The barrier is what stops *new* edits, so only a look made
after it is held can be trusted. If that look finds text, the barrier is let go,
the workspace comes back through the existing path, and the same sentence shows.

Tests, each proved against its own part of the fix by removing that part:

- the whole store change reverted fails four;
- only the **second** look neutralised fails exactly the race test and nothing
  else;
- only the first look neutralised fails three;
- only the component reverted fails the banner test;
- and one test composes the **real** remote store with the **real** barrier and a
  server that cannot be reached: it fails with the fix removed and passes with it.

**A mistake of mine on the way, worth the line.** To restore the fixed files
between those reversions I saved them as `/tmp/u.fixed` and `/tmp/U.fixed`. This
filesystem ignores case, so they were one file: the second copy overwrote the
first and the "restoration" wrote the component into the store, which then did not
parse. Caught because the run printed `no tests` instead of a count, rebuilt from
`HEAD` with the same edit, and the proof redone with names that cannot collide and
a check by hash that every file came back byte for byte.

Not done here, and said so: no acceptance row was added to `ACCEPTANCE-remote.md`,
because the queue quotes that document's row count and editing the queue requires
restamping a status line that certifies rows this change did not review. The
installed check is written into `docs/updater.md`'s acceptance section instead.

## 1.11.6 - the documents and the decision for the SHVIA provider

ADR-107 records why SHVIA is a provider kind and not a preset of the OpenAI-compatible one: the gateway publishes the infrastructures and the models each serves, so the settings screen can offer them instead of asking for `model@infra` typed by hand, and the OpenAI-compatible route it also speaks is the code that already streams and calls tools. The decision is the owner's, with two answers given in the session (the OpenAI-compatible protocol; the choice only in Settings), and what was set aside and why is in the record: the gateway's native chat route (a second streaming client for a control sent to one provider in three), choosing from the chat panel, and signing in with an email and a password (a one-hour token is the wrong thing to keep). AI.md gets the provider row with the key's origin and the gateway's chat limit, which a reply that calls the edit tools can meet; ACCEPTANCE-AI gets row A15, which needs a real key and is the owner's; and security.md says the catalogue the gateway answers is shown and never stored or logged.

## 1.11.6 - SHVIA is an AI provider, and its infrastructure and model are picked from the gateway's catalogue

The assistant had two kinds of provider and a model typed by hand. SHVIA, the owner's AI gateway, already holds the connections to the model providers and publishes what it has, so it is now a third kind: the settings screen takes its address (the official one when left empty) and its key, and once they are saved a button loads the infrastructures and models, and two selectors offer the infrastructure and then the models of it. The saved model is the name the gateway gives, `model@infra`; the infrastructure is not stored, because it is what follows the `@` and a second field could only disagree with the first.

In `notes-ai`, `ShviaProvider` reads `GET /api/v1/profiles` through the same transport as the other providers (https, or http for this machine only, no redirect followed, the key only in its header) and groups the profiles by infrastructure, the gateway's default first and the rest by label. The answer is bounded and read defensively: 4 MiB, 64 infrastructures and 2,000 models at most, unknown fields ignored, a profile whose name the application could not send is left out, a disabled infrastructure is left out, a duplicate is counted once, and anything that is not a catalogue is a protocol error that carries no key. Chat is the existing OpenAI-compatible client pointed at `{origin}/v1/`, so streaming and tool calls are code that was already tested; the model sent is the catalogue's name and `effort` is not sent. `models()`, which is the key test, is the flat list of the same catalogue, so a refused key fails there as it does for the others.

Seven tests against a server on loopback cover the grouping and order, the flat list and the refused key, the refusals and the answers that are not a catalogue, the size and count bounds, the redirect and the addresses that are not accepted (a path, a user, plain http to another host), and a streamed chat whose tool call comes back whole with the catalogue's name as the model and no `effort` in the body. In the application, the settings accept a SHVIA address with no path, require the key like Anthropic does and unlike a local server, allow a SHVIA provider to be saved before a model is picked (the list can only be asked once the key exists), and refuse a chat with no model before anything is sent; `ai_shvia_catalog` is the command that asks, and it is refused while the assistant is off. Four new vitest cases walk the screen: the address is filled in and the key sent once, the list offers the infrastructures with an offline one marked and then the models of the one chosen, a change of infrastructure drops the model that belonged to the other, and a refused key is said in words with no list shown. The strings are in both languages, and the exhaustiveness check that every provider kind has its words now also requires every `ai.shvia.*` key.

What is not proved here is a call to the real gateway with a real key and a model that actually calls the edit tools: no test has one, and ACCEPTANCE-AI row A15 is that walk.

## 1.11.5 - the documents say the 1.11.0 server is signed, the runner exists, and the site's routes are a pull request

Three statements had stopped being true in the last two days and sat in the documents that an agent reads to decide what is the owner's. OWNER-ACTS said the next server to sign was 1.8.0 and then 1.9.0, and now says 1.11.0 is signed (read back from the Release after a fresh download, checksum and `.minisig` against the committed public key) and is what the next deploy installs, because the deploy takes its target from the repository's `version.md`. ADR-103 said nothing about the runner existing: it now records the registration of 08/10, the switch set at repository scope on 09/10, and the measurement that the Linux Rust job takes about twelve minutes on the server against about four on the hosted image, so the runner saves GitHub's minutes and not the clock. PAIRING.md said the site's three routes were not built; they are written and open as a pull request on the site's repository, not merged. The queue gets the closing lines of the round.

## 1.11.4 - lucide-react 1.50.0 to 1.52.0 (Dependabot #44)

The icon library adds icons (rugby-ball among them) and changes the wifi-cog icon, and moves its own build to vite 8, which does not reach this application: it imports its icons by name from the published package. Its dependency ranges are unchanged and it has no install script. The exact version the pull request named is installed, the icons the interface uses are unchanged, the front end builds and its tests pass, and the notice file, which names the version, is regenerated.

## 1.11.3 - jsdom 30.1.1 to 30.1.2 (Dependabot #47)

jsdom is the DOM the front end's tests run in, a development dependency that is not in the application. The release fixes severe slowdowns when building large DOM trees, which regressed in 30.1.0, computed styles after stylesheet and form-control changes, and updates internationalized domain names to Unicode 18. It raises the ranges of several of its own dependencies (undici, data-urls, whatwg-url, lru-cache, @exodus/bytes and two of the @asamuzakjp packages) and adds none and no install script. The exact version the pull request named is installed, the 342 front-end tests pass under it, and the notice file is regenerated.

## 1.11.2 - the test that a stop before anything arrives ends the wait no longer fails on a slow container

On the push of 1.10.38 the Arch job failed once in `a_stop_pressed_before_anything_arrives_ends_the_wait`: it asserts that a call whose stop was already pressed returns in under two seconds, and on that run it did not. The test is about a hang, not about speed: the server in it answers at once, so there is nothing to wait for, and a real hang would last the read timeout, which is far longer than any bound here. The rerun of the same commit passed. I could not make it fail here, 0 in 40 runs idle and 0 in 40 with eight busy loops competing for the cores, so what is known is that the bound was tight for a cold process on a loaded hosted container and not why it took that long on that run. The bound is now ten seconds and the assertion prints the time it took, so if it ever fails again the number says whether it was slow or stuck. The sibling test, which does measure a wait (a provider quiet for two seconds, stop in under one and a half), is unchanged and has not failed.

## 1.11.1 - the apt steps of the CI are bounded and retried, after one hung for six hours

On the push of 1.10.35 the `server HTTPS container` job sat on the step that installs `minisign` until the job's six-hour limit cancelled it, with every later step skipped; the same step had hung once before, in the 1.10.30 run, which a rerun cleared. Both times the apt call on the hosted image simply never returned. The delivery of every version waits for its CI, so one stuck step held the whole chain for the night. That step and the one that installs the webkit libraries for the Rust job now have a step limit, and each apt call has its own `timeout` and is tried up to three times before the step fails. A real failure still fails the step, after three attempts instead of one, and nothing else in the job changed.

## 1.11.0 - a folder made in the remote tree is made on the server when the server can hold it

With the server able to make and list folders (the entry below), the application uses it. `RemoteNotes::tree()` returns the notes and, when the first detailed page carries the key, the folders; `list()` is unchanged for its callers. `create_folder()` posts the path relative to the scope, as every note call does. The `remote_list` command now answers a `RemoteTree` (the marked notes, the folders, whether the server lists folders, whether the list was cut) and `remote_create_folder` is new; both are in the generated types.

In the store, `foldersSupported` comes from the last listing and decides what *New folder* does. On a server that lists folders the application asks the server first and shows the folder only after the answer, so a refusal leaves nothing behind and is said in words under the title bar like any other; the folder is then the server's, not marked *empty*, not removable from the tree, and it survives closing the window. On an older server nothing changes: the folder is made in the window, marked, and becomes real with the first note created in it (ADR-104 stands for that case). A refresh drops a remembered folder as soon as the listing holds it, or a note or a folder beneath it. An older application with a newer server ignores the key and behaves as it did.

Tests: two end-to-end tests against the real server over loopback (`remote_folder.rs`: make, make again, a parent made on the way, listed relative to the scope, still listed once a note is inside, refused names and a file in the way, and a credential without `create`), and in the store and the panel the server's folder as a real one, the call made, the refusal said with nothing left behind, and the old behaviour kept for a server that lists none. The acceptance document has the walk for 1.11.0 as row 24 and says which rows are for an older server. The ADR-104 status names its successor, and ARCHITECTURE describes both paths.

## 1.11.0 - the server makes empty folders and lists them

The remote folder could already show a folder made in the tree, but only as a thing of the window (ADR-104): the server's tree was its notes, a folder was a prefix of some note's path, and the one way to bring one into being was to create a note in it. The owner asked for the real thing, and a real folder needs two things from the server: a route that makes it, and a listing that carries the empty ones. Both are in here, as a minor, because the server the owner runs installs only a signed `X.Y.0` and this adds a route, the way the devices routes arrived in 1.9.0.

`POST /v1/workspaces/{workspace}/folders` takes `{"path"}`, needs `create`, makes the folder and the ones above it, and answers 201 with `created: true`, or 200 with `false` when it was already there, so a retry after a lost answer is harmless. The path is held to every rule a note's is held to, because it is the same question asked about a directory: inside the scope (the scope itself is not a folder to make, and that is answered before the permission check so the refusal does not depend on what the credential may do), under `proposals` in review mode, no hidden segment, portable names, nothing named like a note (`ideas.md` would be a trap for a client that treats it as a folder), no symlink, and no file in the way. That last one was a 500 until a test said so: a path beneath a regular file fails the filesystem call with `ENOTDIR`, which is not "not found", and the walk up the path let it through as an I/O error. It is now a 400 that says a part of the path is not a folder. The audit names the call `folder_create` and, like every other route, never records the path. The route is REST only: the MCP catalogue is untouched, so the parity test between the two does not move.

`GET …/notes?detail=true` carries `folders` on its first page: every folder inside the scope as a workspace path, sorted, the empty ones included, hidden names and the workspace's ignore list left out. A credential that can create can create very many, so the list is bounded at 2,000 and `folders_truncated: true` says it was cut. Later pages carry neither key and the plain list without `detail` is unchanged. The key being there is the capability bit for a client: a server without it has no route either, and nothing else has to be asked. The OpenAPI contract has the path, the `Folder` and `FolderMade` schemas and the two new properties; the file round-trips byte for byte through the formatter that wrote it. ADR-106 records why this is a route and not a placeholder note, and `docs/SERVER-0.5.md` loses the two sentences that said there was no such route.

Nine new tests in `server/notes-server/tests/http.rs` cover it: creation and its idempotence, every refusal above, the need for `create`, review mode, the listing on the first page only, the bound, the plain list and other methods unchanged, malformed bodies, and the audit without the path. The server crate's whole suite passes and clippy is clean for the workspace.

## 1.10.40 - the CI runner image has ssh, file and zip, which the packaging tests call

The first full run on the owner's CI server (08/10) passed every job that runs there but one. `contracts` failed in `test_build_linux.py`: the test puts a fake `ssh` first on the path and runs `build-linux.sh --publish` against it, and the script also calls `scp`, which the image did not have and GitHub's hosted image does. A second look at what else the hosted image has that the packaging tests call turned up `file` and `zip`, so they come too. The image is rebuilt as `tura-ci-runner:2` and the two runners were moved onto it with their volumes, which keep the registration: nothing was registered again, and the containers no longer carry the one-time registration token in their environment, which the first start had left there (it was spent and expired within the hour, but a variable that names a secret is better absent).

The README had the runner release's checksum with one character missing, so the documented `docker build` could never have passed its own check; the image itself was built with the right value. The README is corrected, and the document now says `:2`. Nothing in the jobs changed, and the variable that sends them to the runner is still not set: that waits for a whole run to pass on the new image.

## 1.10.39 - Device sync has the sign-in with the site, from the same component as the remote folder

The sign-in section of the remote folder's panel is lifted out into one component and used by both panels, which differ only in what they do with the answer. The component opens the site, takes the address the browser comes back to, finishes the sign-in and hands the `Paired` it received to the panel; the remote folder configures its connection from it, as before, and Device sync puts the server, the workspace and the `keychain:site` name into the fields of its pairing form and touches nothing else, because the folders to synchronise are the person's to choose and a sign-in has no business guessing them. Signing out forgets the key on the device and empties a credential field only if it named a keychain entry, never one holding a file's path.

The move cost one change of place and nothing of behaviour. `remoteErrorText` goes to a module of its own because the shared component needs it and the remote panel imports the component, which would otherwise have been an import cycle; it is still exported from where it always was. The existing sign-in tests of the remote panel pass unchanged. Three new tests cover Device sync: the form fills with a keychain name and with nothing else touched (no probe, no pairing is started by signing in), the pairing request that follows carries the name in the place of the path, and signing out empties the field only when it held a name. That makes the Device sync entry of the sign-in done; what is left of it is the handler for the `tura://` link, which spares pasting the address.

## 1.10.38 - Device sync pairing accepts a credential kept in the keychain, which it refused before a request was made

The desktop half of signing in to the owner's site (1.10.24) keeps the credential in the system keychain and hands the application a `keychain:site` name to put where a credential file's path goes. The remote folder and the saved Device sync connection accepted that name from the start. The Device sync pairing did not: `Controller::pair` asked `validate_state_location` whether the credential's path was outside the synchronised folder, a keychain name is not a path, and the question failed on it, so a person who signed in and then paired a folder was told the connection was invalid before anything had been sent. Nothing exercised that path, which is how it was written to be correct for files only and stayed that way for a month; it was found by reading the call sites while planning the Device sync sign-in, not by a failure.

A name in the keychain is now checked as a name, by the same function the saved connection uses, and a path as a path as before: a credential file inside the folder being synchronised, a relative path, a name with a slash and an empty one are all still refused. The test was written first and failed on the first assertion with `Invalid`. It drives the real controller: a name nobody stored reaches the point of reading the credential and is denied, one that was stored is read and used, and with nothing listening the answer is the network's. The saved-connection check and the probe already handled the reference and are untouched.

## 1.10.37 - the Linux jobs read the fleet's runner switch, CI_RUNNER, and the runner carries its label

When 1.10.20 made the Linux jobs movable to the owner's CI server it invented the switch:
a repository variable `CI_LINUX` holding a JSON value, and a runner labelled `tura-ci`.
Since then the fleet has written its own norm into `CLAUDE.md` (the CICD-RULE block, from
the single source in repodocs): the job reads `vars.CI_RUNNER`, the label is `shvia-ci`,
the variable is set at repository scope and never at organisation scope, and a runner for
a public repository is registered only by the owner's word. This aligns to it, for the
plain reason that a switch that is different in one repository out of ten is a switch
somebody gets wrong at two in the morning. The expression keeps the one thing the fleet's
does not have, the fork guard: a pull request from a fork runs on GitHub's machines whatever
the variable says. A manual run can still try a runner without setting anything, through
the `runner` input of the workflow.

The runner image's default label becomes `shvia-ci`, and its README is rewritten for two
changes of method. The registration token goes through a file only its reader can read and
is shredded afterwards, where the first README put it on a `docker run` command line, which
is where `ps` shows it to every user of the machine. And the README names the setting the
norm makes mandatory for a public repository, *Require approval for all external
contributors*. ADR-103 records the change of name, and that the owner gave the word to
register on 08/10/2026. This push registers nothing and moves no job: the runner is
registered after it, and the variable is set only after a full run on it has been read.

## 1.10.36 - tauri-plugin-updater 2.13.0 to 2.13.1 (Dependabot #49)

The plugin that installs updates, so its sources were compared and the part of it that matters was exercised. The source difference between the two releases is one line in a test. Everything in it moves through the manifest: the file-type sniffer `infer` 0.19 to 0.22, which the plugin uses to check that a downloaded update is the kind of package it expects (a deb, a gzip, an installer), `dirs` 6 to 7 on Linux and `windows-sys` 0.60 to 0.61 on Windows. The sniffer is the one that could have turned an update away, so the new one was run against the three packages the feeds publish today, the deb, the AppImage and the macOS archive, and answers exactly as the old one does: the deb is a deb, the archive is a gzip, and the AppImage, an executable, is none of the archive kinds. The check on the signed version, `verify_signed_version` and the `requireSignedVersion` setting that ADR-101 turned on, is untouched by the diff, and the test that reads the shipped configuration through the plugin's own type and the publication tests pass. In the lockfile three duplicates disappear (an older `infer`, `cfb` and `dirs` 6; the `dirs` the application's own data-directory lookup uses was already version 7). The exact version the pull request named is installed, and the notice file is regenerated.

## 1.10.35 - tauri 2.12.0 to 2.12.1 (Dependabot #48)

A patch release of the framework. The sources of the two releases were compared: the
only change outside the version strings is that the `transparent` builder methods of the
webview and window builders stop being compiled out on macOS when the private-API feature
is off, a build compatibility fix for a method this application does not call (it opens
opaque windows). No permission file changed.

What the lockfile does is wider than the one crate, and it is only visible by comparing
the package lists and not from the summary cargo prints: updating `tauri` also reseats
twelve Windows-facing crates (`errno`, `rustix`, `socket2`, `tempfile`, `os_pipe`,
`winapi-util`, `dirs-sys`, `uds_windows`, `rustls-platform-verifier`, `muda`, `tray-icon`
and `window-vibrancy`) from `windows-sys` 0.60.2 to 0.61.2, both of which were already in
the tree. That affects only the Windows build, which a patch push does not run (ADR-103),
so it is not covered by this push's CI; the first full run that does cover it is
requested by hand right after the Rust bumps of this round have landed, and the nightly
and the 1.11.0 minor repeat it. The exact version the pull request named is installed, and
the notice file is regenerated.

## 1.10.34 - tauri-plugin-shell 2.3.6 to 2.4.0 (Dependabot #46)

The plugin the application opens links in the system browser through, which makes it the one place an injected link could reach a shell, so the sources of both releases were compared and not only the notes read. Nothing that decides what `open` accepts moved: the validation expression (`mailto:`, `tel:` and http or https), the scope code and the permission files are identical, and the only edits are the move to edition 2024, formatting, and an `allow(deprecated)` on a use of the `open` API that the plugin has marked deprecated in favour of its opener sibling since 2.1.0. The application's own `shell_open` command, which checks the scheme again in Rust before it calls the plugin, and the capability, which scopes `shell:allow-open` to http and https, are unchanged. The dependency on tauri rises to 2.12, which the application has. The exact version the pull request named is installed, and the notice file is regenerated.

## 1.10.33 - tauri-plugin-dialog 2.7.3 to 2.8.1, Rust and JavaScript together (Dependabot #42 and #43)

The file dialog the application uses to pick a folder, a credential file and a PDF, in both halves that have to stay on the same version. The sources of the two releases were compared rather than their notes read. The Rust crate is the move to edition 2024 and its formatting, with the dependency on tauri raised to 2.12, which the application has; no permission, no function and no behaviour differs, and the capability file still grants `dialog:allow-open` and nothing else. The JavaScript package is documentation and types, the one substantive change being that the return type of `open` is derived from its options, which the front end's type check covers in the three places it is called. The dialog crate pulls its filesystem sibling along, `tauri-plugin-fs` 2.5.2 to 2.6.0, which is the one place the word could alarm in this project, so it was compared too: the same edition-2024 rewrite and `io::Error::other` in place of the longer spelling, no permission file changed, and the application neither registers that plugin (it initialises the dialog, the shell and the updater) nor grants any `fs:` permission, which the gate checks. The exact versions the pull requests named are installed, and the notice file is regenerated.

## 1.10.32 - jsdom 30.1.0 to 30.1.1 (Dependabot #47)

The DOM the front-end tests run in, a development dependency that ships nothing. Its release notes are a list of fixes to focus and blur ordering (the 30.1.0 regression of spurious blur and focusout events when the focused element is removed), CSS importance handling, XML serialisation and selector matching. Focus order is what the editor, dialog and menu tests lean on, so the whole front-end suite was the check, and it passes on the exact version the pull request named. The notice file does not change, since it names no development dependency, which is also why this pull request was green when its siblings were not.

## 1.10.31 - @codemirror/state 6.7.5 to 6.7.6 (Dependabot #45)

A patch release of the editor's state package, the one the selection, the undo history
and the transactions of this application's editor are built on, so it was read before it
was taken. Its whole entry is one fix: cursors produced by `changeByRange` are now
associated with the text they inserted. This application never calls it, but the commands
it takes from `@codemirror/commands` do, six times (deleting, splitting a line,
transposing characters, newline with indentation, and the line-wise commands), so that is
where it could show. The editor tests pass, as do the ones that dispatch the assistant's
edits as one undoable transaction and swap a remote note's text while keeping the cursor. The exact
version the pull request named is installed, and the notice file is regenerated.

## 1.10.30 - lucide-react 1.49.0 to 1.50.0 (Dependabot #44)

The icon library gains an icon and changes two (nut, nut-off) and fixes attribute escaping in its SVG builder, a function this application does not call; it imports its icons by name. The exact version the pull request named is installed. The icons the interface uses are unchanged, the front end builds and its tests pass, and the notice file, which names the version, is regenerated.

## 1.10.29 - vite 8.3.1 to 8.3.2 (Dependabot #41)

A patch release of the build tool: bug fixes in the CSS preload when a build returns URLs with queries, in the file watcher and in dependency optimisation, plus its own bundled dependencies. The exact version the pull request named is installed, not the newest the range would allow (8.3.4 exists), because that is the one that pull request's checks ran on. The front end builds and its tests pass, and the notice file, which names vite's version, is regenerated; that stale notice was the only reason the pull request's contracts job was red.

## 1.10.28 - the server image builds on rust 1.99.0 (Dependabot #40)

The Rust toolchain image the server is built in moves from 1.98.1 to 1.99.0, on the digest the pull request pinned. The tag has been published again since the pull request was opened (it resolves to another digest today); both digests exist in the registry and carry the platform the build uses, and the one kept is the one the pull request's own run built the server container with, which is the only evidence of a build that exists. Dependabot will propose the newer digest when it next looks. The final image is the Debian slim one and is not changed.

## 1.10.27 - the queue index is re-measured: one row retired, two corrected, one added

The status line of `.continue/README.md` says every row below it was checked against
what it names, so editing the file is a claim, and this edit re-measured instead of
restamping. Four rows changed.

The intermittent-test row leaves. It named its own exit, that the macOS CI run a week
without the failure, and the cause (a child process holding a copy of the descriptor
of an activity lease while it spawns, found on 24 September and fixed in 1.8.62) has
a measurement behind it: the macOS Rust job has run more than seventy times since,
on pushes, pull requests and the nightly schedule, and has not failed once. The
history of how it was found stays in the changelog and the queue, which is where a
finished thing's record belongs.

The desktop-update row said the feeds were at 1.8.58 and 1.7.21. Read from outside
today, all three are at 1.10.25 (the owner publishes the patches), and the macOS one
is in step with Linux. A section of `docs/updater.md` records the measurement and a
finding the old one could not have had: decoded, the trusted comment of each published
signature ends in `version:1.10.25`, which is what ADR-101 asked of the publisher in
1.10.6. The chain from publisher to feed to a build that insists on it has been
observed in production now, and not only in the test of each half. The 24 September
section stays as the record it is.

The AI assistant row said nothing was built, which stopped being true in 1.10.0 and
has not been true for five versions; it now says what exists and that what remains is
the owner's walk with a real key. And the remote folder, which has had twenty-two
rows of acceptance and no row in the index, gets one.

## 1.10.26 - the Windows crash-loop leg blocks like the others, after fifteen nights green

The Windows leg of the crash loop was made non-blocking on 1.8.45 while it was
diagnosed: it died silently in two runs out of three, with an exit status that was a
SIGKILL of the shell itself and not of the writer it was meant to kill. 1.8.46 ended
the writer with `taskkill` on the Windows pid, and the line that kept the leg from
failing the workflow said to be removed after ten nightly runs in a row.

The nightly schedule has run it fifteen times in a row, 24 September to 8 October,
read as the `windows-latest` job of each scheduled run and not as the run's own
conclusion (which `continue-on-error` would have kept green whatever the job did):
fifteen jobs, fifteen `success`. So the line is gone, and a Windows failure of the
crash loop now fails the workflow as the Linux and macOS ones do. The one place that
described the leg as non-blocking, the architecture page's testing table, is
corrected in the same pass, and with it the claim it made next to it that the loop
runs on every push on all four systems, which has been Linux and Arch on a push and
all of them on a minor and every night since ADR-103.

## 1.10.25 - the echo blocks are regenerated from repodocs

The marked rules in `CLAUDE.md` and `AGENTS.md` are rewritten from the single
source at [samirhvbr/repodocs](https://github.com/samirhvbr/repodocs):
`QUEUE-RULE`, `RELEASES-RULE`, `LANGUAGE-RULE`, `COMMIT-RULE` and `CICD-RULE`.
A block is replaced whole between its markers, heading included — which is what
stops a local edit from surviving a regeneration and confusing the next reader.

`QUEUE-RULE` is new and arrives here for the first time: `.continue/` holds work
that does not exist yet, and a document leaves it when — and only when — the
thing it describes **exists**. Length, language and untidiness are not exit
conditions. **Never empty that folder as tidying.**

## 1.10.24 - the desktop can sign in to the owner's site and keep the connection's credential in the keychain

The application's half of ADR-105, for the desktop, tested against a site that plays
the contract in `docs/PAIRING.md`. The half that is not here is the site's own three
routes, which are in a repository this session does not have, so a sign-in against
the real site has not been done and the acceptance rows for it (20 to 22) are the
owner's.

A credential can now live in the system keychain. Where a connection's configuration
holds the path of a credential file, it may hold `keychain:<name>` instead, and
nothing about any configuration format changed to allow it: the field is a string
already. The sync client reads either through one function, from a store the
application installs at start (`SystemCredentials`, account `cred:<name>` under the
service the AI assistant's keys already use). There is no fallback to a file: on a
system with no keychain a reference to it is a credential that cannot be read, and
says so as a missing one does. A name has to be a short token, checked three times
(when it is configured, when it is read and once more where it meets the keychain).
It was proved against this repository's real server over a loopback socket: the
remote folder creates a note with the credential only in the keychain and the file it
came from deleted, and the same configuration is refused once the credential is
forgotten.

The pairing client does the application's part of the flow. It makes a 256-bit
verifier with the system's random source and its SHA-256 challenge (the unit test
checks the example in RFC 7636), a `state`, and the address the browser is sent to;
it reads the address the browser comes back to with no tolerance (anything but
exactly `tura://pair` with a `code` and this request's `state` is refused, and a
refusal from the person is a different answer from a stranger's redirect); and it
trades the code for the credential over the transport every other connection uses,
with no redirect followed, no proxy and an answer bounded at 8 KiB. **The secret
goes from the site's answer to the keychain inside Rust and is not returned**: what
the caller, and so the page, gets is the origin, the workspace, the device's name
and `keychain:site`. The origin has to pass the address policy, the workspace the
rule a configuration's has, the credential the shape of one, or nothing is stored,
and a good credential is not replaced by one that failed. Seven tests against a
fake site cover the happy path, a code that is good once, a code taken to the
exchange with another verifier (the link another application claimed), a redirect
that is not this request's, which never reaches the site at all, every wrong answer
the site could give, a busy or absent site, and the credential that must survive a
failed sign-in.

In the remote panel, a *Sign in with your site* section sits above the form that is
still there: the site's address, a name for the device, and a button that opens the
browser. A desktop browser with no handler for `tura://` shows nothing, so the person
pastes the address the site's page shows (the contract now asks the page to show it,
with a Copy button) and finishes. A sign-in is over whatever happens, since a code is
single-use, and a signed-in connection offers *Sign out of this device*, which forgets
the key here and says plainly that the key still works for anyone who has it until it
is revoked on the site. Left for the next piece: the handler for `tura://` (a plugin
to measure, and the registration in each package), the same section in Device sync,
and the mobile application, which does not exist yet.

## 1.10.23 - a device will get its cloud connection by signing in to the owner's site, and the contract is written down

No code in this one: the decision and the contract, because half of what is decided
is not in this repository. The owner asked that signing in on a phone bring the cloud
connection with it, since typing a 60-character credential on a touch keyboard is how
one ends up in a note or a screenshot. Of three options the owner chose the site's own
login. The application opens the site in the system browser, the person signs in and
consents there, and the application receives a credential for that device: OAuth 2.0
authorization code with PKCE, the shape RFC 8252 prescribes for native applications,
with the site as the authorization server and the notes server not involved at all.
The secret never travels in a URL: the redirect carries a single-use code, and the
credential is the answer to a POST that only the application that started the flow can
make, because only it holds the verifier. A `tura://` link can be claimed by another
application on the device, which is exactly the attack the verifier exists for.

`docs/PAIRING.md` is the contract and ADR-105 the decision. It says what the site
implements (a consent page, a mint through the `tura-credential` wrapper that already
exists, a store with a 120-second lifetime, and the exchange, with the one rule that
every refusal is the same refusal), and what this repository implements (a credential
kept in the system keychain that the remote folder and Device sync read where they read a
file today, a pairing client in Rust, the deep link, and the entry on the panels). The
credential file stays for a server with no site, and the pairing code with no account was
set aside as the runner-up that can sit beside this one later. The queue has the
pieces: the keychain credential, the pairing client against a fake site, the desktop
entry, the three routes of the site (the owner's, in a repository this session does not
have), and the mobile glue, which waits for an installable mobile application.

## 1.10.22 - a folder can be made in the server's tree, and it exists in the window until a note is made in it

The owner asked to be able to make folders and subfolders in the cloud. The server
has no empty folders: it lists notes, a folder is a prefix of a note's path, and its
API has no route that makes one (ADR-099 left that out on purpose, and adding it
means a server version that the owner has to sign and deploy, while the server they
run is on 1.9.0). So this does the part that needs no server: *New folder* in the
remote tree, and in the menu of a folder for a subfolder, makes the folder at once,
empty and marked as such, and opens every level of it. It lives in the window, in
memory, and becomes the server's when a note is created inside it, which is already
how a folder comes to exist there (`parents`, 1.9.8); the next listing then drops it
from the window's list. A path may have several levels (`ideas/2026`), a folder that
only exists here can be removed, and closing the application forgets it. Nothing is
sent to the server when the folder is made and nothing is written anywhere.

Right-clicking a folder, or its `⋮` button, also offers *New note here* and *New
folder here*, with the prompt starting from the folder's path, which is the way to
make a note in a folder that has nothing in it yet. A folder the server already has
is never marked empty and has no *Remove* entry. ADR-104 records the decision and
what it is not: it does not make an empty folder permanent, and the tooltip says so.
A permanent one needs a route on the server, which can come later and be used when
the server has it.

One existing test selected a folder by a button whose name matched its path, and now
matches two (the folder and its `⋮`); it selects by title. Tests: five for the tree
(a folder appears, empty and marked; the path rule; the menu from a folder with the
prompt starting from its path; forgetting one made here and not one the server has;
a folder shown when the server has no notes at all) and three for the store.

## 1.10.21 - exercise the publish helper with GNU tools on macOS

The full local gate exposed a platform mismatch in the co-tenant fixture: the
Linux publish helper needs dd's nofollow flag and GNU stat's size format, but the
Mac supplied BSD tools. On macOS only, the fixture places Homebrew's real GNU
tools in its private PATH and names the missing dependency when unavailable.
The helper itself and Linux execution are unchanged. The fixture passes with
Python 3.14 and coreutils, including both existing symlink rejection cases.

## 1.10.21 - update source-map-js to its patched release

The required dependency audit found GHSA-68fv-2mgg-jv7q in the locked build-time
source-map-js 1.2.1. Update only that transitive package to 1.2.2 within its
existing range. A clean npm installation reports no known vulnerabilities.

## 1.10.21 - keep remote save warnings stable while editing

A rejected remote save removed its banner whenever typing changed the transport
state to pending, then restored it on the next refusal, moving the editor with
every pause. Keep one warning mounted across edits, in-flight retries and changed
failure causes. Clear it only when the current buffer is acknowledged or an
explicit conflict/deletion/replacement takes over; an acknowledgement for older
text and a merge still awaiting upload do not clear the failure. Retain retry and
local-copy actions, disabling duplicate retries while a save is in flight.
Regression tests exercise the real editor and preserve the warning and editor DOM.

## 1.10.21 - recover remote revision tags altered by gzip proxies

The installed 1.10.20 still could not save through the production proxy chain.
Read-only checks found a weak ETag with an additional -gzip suffix; removing both
transformations recovered exactly the revision in the detailed listing. The prior
fix removed only the weak prefix. Strip the known compression suffix only when its
remaining payload decodes as the server's complete BaseRev, keeping the original
revision bytes for conditional writes. A proxy regression covers saves, rename,
delete and stale-write conflicts; malformed tags remain rejected. No production
note was changed during diagnosis.

## 1.10.20 - the Linux CI jobs can run on the owner's CI server, off by default, and the disk tests have a job of their own

The second step of ADR-103. The image for a GitHub Actions runner that holds the
Linux jobs is defined in `tools/ci-runner/` (Ubuntu 22.04 with the Tauri system
libraries, the runner release pinned by version and checked against its published
checksum, which was also compared with the copy already on the server), and it was
built there. A container and not the host's own user, because this repository is
public and the jobs run code that a Dependabot pull request brings in; `sudo` in
that container is root of the container only.

`ci.yml` now reads a repository variable, `CI_LINUX`, for the `runs-on` of
`contracts`, `frontend`, `dependency advisories` and the Linux leg of `rust`. Unset,
nothing changes: they run on GitHub as before. Set to the runner's labels, they run
on the server. A pull request from a fork never reads the variable, so its code runs
on GitHub's machines and not on the owner's; a manual run can try the runner without
setting anything (`gh workflow run ci.yml -f linux=...`); deleting the variable goes
back.

The full-disk test and the one-second rule moved out of the `rust` job into a job of
their own that always runs on GitHub's hosted Linux. They need the machine itself:
the full-disk test mounts a filesystem of its own in a user namespace, which was
tried inside the container with seccomp, AppArmor and the masked system paths each
lifted in turn and still refused, and lifting more than that is more than a public
repository's runner should be given; and the one-second rule watches 21 000
directories against the host's inotify limits. Everything they check is still
checked on every push.

**The runner is not registered.** Registering a self-hosted runner on a public
repository is the owner's act, and the attempt to do it from this session was
refused, which is the right outcome and not one to route around. The commands, the
trial run and the way back are in `tools/ci-runner/README.md`. Until the owner runs
them the repository behaves as it did, plus the new `disk` job.

## 1.10.19 - the macOS and Windows jobs run on a minor and every night, and the Linux ones on every push

Every push ran fourteen jobs on GitHub's hosted machines, and the owner found the
GitHub limits too low for a loop that pushes a version at a time and waits for each.
The measured picture is that the repository is public and none of it is billed (the
run of 1.10.14 reads zero billable milliseconds), so the limit that bites is time:
the run took ten minutes, the Windows job alone 597 seconds, and the macOS jobs
another four. Those are the two systems that cannot be run anywhere else, which is
why they are the ones that move.

A new first job, `plan`, decides which systems a run uses, and the other jobs read
its answer. A push to `master` that is not a minor runs the Linux jobs; a push
whose version ends in `.0`, the nightly schedule (it was weekly, and is now daily so
that these jobs never go a fortnight unobserved), a manual dispatch and a pull
request labelled `full-ci` add macOS, Windows and the iOS core. The crash loop's
workflow takes the list as an input and still runs all three on its own every
night. The decision was exercised for every event and version shape, including that
`1.10.10` is not a minor and `1.11.0` is. ADR-103 records it, with what it costs:
a break found only on Windows or macOS is now found by the night's run or by the
minor and not by the push that caused it, and a red nightly is a red `master` like
any other.

This is the first of two steps. The second moves the Linux jobs that do not need
Docker or an Android toolchain onto the owner's CI server in a disposable container,
which is a separate change because it is infrastructure and has to be tried before
it is trusted.

## 1.10.18 - Cloudflare turns the server's ETag into a weak one, and every write failed

The owner ran one command, at the end of the previous entry: the headers of a
read of `IP-Server.md` through the real proxy chain. This is what that bought.

**What is measured.** The read answered `200`, `server: cloudflare`,
`vary: Accept-Encoding`. The `etag:` line is the one line the tool masked, because
it looks like key material, and the mask kept the punctuation:

    ••••: ••"••••…••"

`etag` is the four bullets. A strong tag would put the quote straight after the
colon; here **two characters stand in front of the opening quote**, and the only
two that fit are `W/`. That is an inference from the shape of a masked line, not a
reading of the value, and it is held as one.

**What is reproduced.** A proxy in the test that does what Cloudflare does — puts
`W/` in front of the tag of every answer — and nothing else. Through it, the same
client against this repository's own server:

    the save was not accepted: Err(Invalid)

`Invalid` is the sentence on the owner's screen. With the fix, the same test saves,
renames and deletes. A second test reads the header the client would see through
that proxy, so a proxy that did nothing could not make the first one pass.

**Why only writes broke, which is why it took so long to see.** The server's tag is
the revision itself, base64url of its JSON, and `if-match` is accepted only as
`"…"`. Reads need no tag from the client; the listing carries its tags in the JSON
body, which no CDN rewrites; only the header does. So the tree filled, notes opened,
the marks said *same* and *different* — and the first `PUT`, `POST …/moves` or
`DELETE` sent `W/"…"` back and got `400 invalid_etag`. The client's `refusal()`
turns every `400` into `Invalid`, and `Invalid` is worded as *the settings are not
valid*. Nobody had saved through the proxy: the loopback tests talk to the server
directly, which is the one path production does not have.

**The fix is one function at the one place the header is read.** `strong()` drops a
leading `W/` where `read()` takes the ETag, so everything built on a tag sees the
form the server speaks: the buffer's `If-Match`, the `etag_hash` that marks a row,
and the string comparison that notices another device's change. There is one reader
of an etag header and one sender of `if-match` in the whole tree, both in
`notes.rs`; that was checked rather than assumed. The payload inside the quotes is
the origin's and is not touched.

**A reasoning mistake, corrected where it was made.** The previous entry held the
Cloudflare explanation weak because the client sends no `Accept-Encoding`, so
nothing asks for compression, and compression was what I believed made Cloudflare
weaken a tag. The owner's `curl` asked for none either, and the tag came back weak.
The observation beat the argument.

**What this does not do, stated so it is not read as done.**

- **Not verified against production.** The proof is a proxy that imitates the
  mechanism. Whether a save now works through the real Cloudflare is
  `ACCEPTANCE-remote.md` row 17, and only the owner can walk it.
- **The server is unchanged.** It could accept `W/"…"` too, which would make it
  indifferent to this for any client. That ships only with a minor release, because
  `deploy-server.sh` derives `X.Y.0` and a signed binary per minor; so it is a
  deliberate follow-up, not an omission.
- **A `400` still reads as bad settings.** `refusal(400)` returning `Invalid`, and
  discarding the server's own error code, is what made this look like a
  configuration problem for a day. It is the same defect as 1.6.10 and 1.6.69 in a
  third place, and it is still there.

## 1.10.17 - a note the server will not take said nothing, and the way out said something false

Reported from use, with two screenshots and an offer to send a log: the owner
could not open `teste.md`. The screenshots had the answer, and it is not in a log.

`IP-Server.md` was open with an edit the server had not taken: an amber dot on its
tab, *Not saved* on the right of the status bar, and on the left *"The sync
settings or the saved sync state are not valid."* The application refuses to leave
such a note, deliberately — its text is the only copy, and `remoteDoc.open` throws
rather than drop it. That is right. What reached the owner was wrong in three
separate places, and each one on its own would have made this undiagnosable:

- **The refusal was shown as *"This storage does not support that."*** The error
  is `unsupported` with `cap: "remote note has unsent changes"`, and `errorText`
  rendered every `unsupported` with one generic sentence that never reads `cap`.
  A refusal about *leaving a note* was reported as a fact about the disk. It now
  says the note has changes the server did not take, that it stays open, and the
  two ways out. The `cap` string is one exported constant, because it was compared
  in two files, and a string compared in two files is how this happens.
- **Clicking a remote tab swallowed the refusal.** `Tabs.tsx` ended that click in
  `.catch(() => {})`: the tab was pressed and nothing happened, with no way to tell
  a refusal from a broken button. It reports through the same banner the tree does.
- **The note itself said nothing.** Offline has a banner because it fixes itself;
  conflict has one; gone has one. A note the server *refused* — the state that
  blocks leaving it — had none. It has one now: which note, why, that the text is
  kept, *Try now*, and *Save a copy to the local folder*.

Three tests, and each was run both ways. Two failed on the old code for the right
reason. The third, on the tab, first failed for a wrong one — my selector matched a
local tab of the same name — so that red proved nothing; with the selector fixed it
fails on `expected null to deeply equal { code: 'unsupported' … }` when the empty
`.catch` is put back, and passes with the fix.

**What this does not fix, and the entry should not blur it.** The edit was refused
by the server, and *why* is open. What is established: `remote-notes.json` is valid
(origin, workspace, a credential file at `0600`, 104 bytes, regular); this
repository's client and server **save that exact text** over loopback with an
unscoped credential; and the client's `refusal()` maps HTTP `400` to `Error::Invalid`
— so a `400` from the server reads as *"your settings are not valid"*, and the
server's own error code in the body (`invalid_etag`, `invalid_json`) is discarded.
That is the defect of 1.6.10 and 1.6.69 again, in a third place. What is not
established is what the production server answered. Cloudflare and Apache sit in
front of it, and a mangled `If-Match` would produce exactly this `400`; but the
client asks for no compression, which is what would make Cloudflare weaken a tag,
so that is a candidate, not a finding. The datum that decides it is the headers of
a read of that note through the real proxy chain (the `etag:` is not a secret).

**It is deliberately not in the queue yet.** `tools/queue-stamp.sh` makes any edit
to `.continue/README.md` restamp its status line, and that line certifies *every
row checked against what it names*. Adding one row would have meant certifying
twenty I had not reviewed — the exact thing that script exists to stop. The open
question lives here until it can go in with a review that earns the stamp.

`ACCEPTANCE-remote.md` row 16 provokes the state with a credential that can only
read, which needs no broken server.

## 1.10.16 - the divider wrote a variable no rule read, for sixteen days

Reported from use: *"the pointer changes to drag, and holding the left button
does nothing."* The pointer was right and so was the drag. What was dead was
what the drag was supposed to move.

`Divider` writes `--split` on `.panes`, and one rule in `styles.css` turns it
into a width. That rule was written on 08/09 (0.12.3) as
`.pane-split .editor { flex: 0 0 var(--split) }`, when `.editor` was a direct
child of `.panes`. On 17/09 (1.6.15, the Markdown row for the touch keyboard)
the editor went inside an `.editor-wrap`, and the rule kept naming `.editor`:
now a grandchild. A flex declaration on a grandchild is not what lays out the
panes, and `.editor-wrap > .editor { flex: 1 1 auto }`, of equal specificity and
later in the file, would have beaten it anyway. The variable was written and no
rule read it. Nothing failed: the divider's own tests check the variable, and
nothing checked that the stylesheet *uses* it on an element the layout honours.

**Measured, with the real stylesheet in a browser engine** and the DOM the
components render, class for class (`Editor.tsx:310`, `Preview.tsx:134`):

| | editor | preview |
|---|---|---|
| old CSS, `--split` set to 30% or to 70% | 768 | 827 (both times, identical) |
| old CSS, short note beside a long preview | **139** | 1456 |
| old CSS, long note beside an empty preview | 1441 | **154** |
| new CSS, `--split` at 20 / 30 / 50 / 70 / 80% | 318 / 478 / 798 / 1118 / 1278 | the rest |
| new CSS, divider untouched, any of the three contents | 798 | 798 |

**That also corrects something said one commit earlier.** The three screenshots
of 1.10.15 showed the divider at about 50%, 35% and 55%, and the reading offered
was that the owner had dragged it. It had not, and could not have: each pane was
as wide as its own content, which is the table above. A guess about a cause,
labelled as a reading, was wrong, and the first measurement is what showed it.

The rule now names `.editor-wrap`, the element that is a flex child of `.panes`.
The 2.5px is half the divider, so 50% is exactly even, and the preview takes the
rest from a zero basis: an `auto` basis would size it by its content again, the
same bug from the other side. The dead `.pane-source .editor` selector had the
same mistake and is corrected with it.

**The narrow layout was checked too**, because the media query turns `.panes`
into a column and the basis changed under it. At 375px, with the query matching
and the direction `column`, the old CSS gave the editor **63px** of height beside
a 437px preview — the same content-driven squeeze, vertically — and the new one
gives 248 / 253. The divider has no height in that layout, so there is nothing
there to drag; not changed here.

**The regression net is a contract test, not a width.** jsdom has no layout, so
nothing in the suite can assert a pixel. What went wrong can be asserted: every
rule that reads `--split` must select an element that exists in the rendered
split and is a direct child of `.panes`. It fails on the old stylesheet with
*`".pane-split .editor" is a direct child of .panes … expected <div
class="editor-wrap">`*, and passes on the new one. A second test pins the
mouse half of the drag — `mousedown`, a move to 40%, the 80% limit, release —
which worked all along; it is there because it is the half the report was about.

**Two mistakes of my own on the way, both worth the line.** The contract test
first read the stylesheet with `node:fs`, which passed in the test runner and
broke `tsc` — the frontend has no Node types — and `tsc` runs inside `npm run
build`, so it would have broken the release build. I read the success off a
`head`, which swallowed the exit code, and caught it only by reading the error
text. Then `?raw` turned out to hand the test an **empty string**, because
Vitest blanks every `.css`; a loop over zero rules passes, so the test opens by
asserting that something reads `--split` at all, and that assertion is what said
so. `vite.config.ts` lets exactly that one import through.

`ACCEPTANCE-0.1d.md` row I8 now says what the defect would have shown on the
first day — the same width whatever the note holds — and to check it on a note
of the server's folder as well.

## 1.10.15 - the second remote note opened on the first one's text

Reported from use, with three screenshots: `IP-Server.md` open and correct, then
`teste.md` opened over it. The editor still showed IP-Server's twelve addresses.
The status bar said **0 words, 0 characters**, the preview was empty, and the
header said *Saved on the server*. Four places reading one note and disagreeing
with the fifth. The local editor never did this, which was the owner's own
observation and the one that pointed at the right place.

**The store was right and the view was stale.** `teste.md` really was empty, and
the status bar and the preview are built from the store. Only the editor held
other words, because its view was never rebuilt.

The view is rebuilt when a dependency list changes, and that list started with
`key.split(":")[0]` — the document id with its `:<savedVersion>` suffix cut off.
The line is from 0.6.1 (07/09), when every id was a UUID: no colon, so the split left the
whole id and looked right. ADR-099 then gave remote notes the id `remote:<path>`
(1.9.11, 29/09), and the split left the word `remote` — **identical for every note in the server's
folder**. Opening one remote note over another changed nothing the list could
see, so the view stayed on the first note's text. Measured, not guessed: the two
ids reduce to the same string, and the three switching tests below fail on the
old line and pass on the new.

**It was worse than a wrong picture.** With the first note's text still in the
view, the first keystroke handed the store *that text plus the character* as the
second note's content, and the save carried a valid tag. Nothing is refused
there, because the server has no way to know the text is the wrong note's. An
empty note would have become a copy of the one before it, which is merely
untidy. **A note with words, opened after a different note, would have been
overwritten with the previous note's text** — and the write route keeps no earlier
copy (read in `api.rs`: no trash, no history; only the operator's offline backup,
if one was run, is a way back). Nothing on screen says it happened.

The list now keys on the document's whole id. A rename changes a remote note's id
(a path is its identity), so the view is rebuilt there too, and a test pins that
the text survives it. Local notes are untouched: their id never had a colon, so
the dependency is the same value it always was.

**Why no test caught it in the days since the remote editor shipped:** every test
of the remote editor opens *one* note. The bug needs two. The new tests switch A to B,
type in B and read what the store holds, and go back to A.

`ACCEPTANCE-remote.md` gains row 15, the owner's version of the same: two notes
one after the other, one of them empty, in both orders, then read the first on
the server. It is the step that would have shown this on the first day.

## 1.10.14 - an open remote note follows the server every ten seconds, and edits that did not collide are joined

Two apps with the same remote note open used to learn of each other only when one
of them saved and the server refused the save, which is what made it feel like
the screen needed a reload, and which asked for a comparison even when the two
edits were a paragraph apart. The open note is now read from the server every ten
seconds while its window is visible, and the reading reconciles with the buffer.

What it does with a newer copy on the server depends on what the buffer holds. If
nothing is unsent, the server's text replaces it, as one change that keeps the
cursor where it was in the words (it moves by as much as the change above it took
or gave) and is not an edit, so it is not sent back. If there is unsent text, the
two edits are joined by a three-way merge, line by line, against the text the
buffer was read at, which the store now keeps as `base`; if they did not touch
the same lines or lines next to each other, the joined text replaces the buffer
and is saved at the server's tag, and if they did, the buffer is untouched and the
conflict screen that already existed appears. A save the server refuses as stale
takes the same road with the note it answered with, so it, too, joins where it
can instead of stopping. The status bar says for a few seconds which of the two
happened. The tree of notes is read again once a minute, and when the window is
looked at again.

The merge is a new function in `notes-core` over the `diffy` crate, and it only
says yes when sure: conflict markers never enter a note, a note beyond 2 MiB or a
merge that cannot run is a conflict, and when only one side changed its bytes come
back exactly. It lives in Rust and not in the page because that is where the text
logic of this application lives, and it runs off the webview's thread. The read is
the whole note, because the server answers no conditional request; that is a saving
for later and needs no change in an older server.

The care is in the races. A read is dropped if anything happened to the note while
it was on the wire: a save of ours that finished meanwhile would look, from an
older answer, like a change on the server and regress the note; text typed while
the merge ran would be replaced by a merge of the text from before the last
keystroke; a word being composed would be broken. Each of those has a test of its own. A save that triggers a reconciliation does not wait for the save it
queues, since a save queued behind itself would wait for itself. After a failure
the wait doubles to a minute and returns to ten seconds on the first good read; a
hidden window asks nothing and asks once when it is shown again; a window that is
visible but not focused keeps asking, because two windows side by side is the case
this is for. One open note costs six requests a minute of the credential's sixty.

Tests: ten for the merge (distant edits, both ends, the same line, adjacent lines,
exact bytes when one side did nothing, no final newline, empty base, no markers,
the size limit, swapped sides), thirteen for the store (each outcome, each race,
the delay), seven for the timers, two for the editor's cursor and one end to end
through a real CodeMirror. The walk for the owner has four new rows
(`ACCEPTANCE-remote.md` 11 to 14), because two real apps against a real server
is the one thing none of this stands in for. ADR-102 records the decision and
what was set aside (a stream from the server, and a CRDT).

## 1.10.13 - a note in the server's tree can be renamed with a right-click, without opening it

Renaming a file by right-click already worked in the local tree. The server's
tree had no menu at all: a remote note could be renamed only after opening it, from
the `⋮` menu of the editor, which meant opening a note you did not want to read in
order to change its name. Each note in the server's tree now has the same two
doors as a local one, a right-click and a `⋮` button for whoever has no right
button, and the menu has the action the editor's has, *Rename or move on the
server*. It asks for the new name with the same prompt, completes `.md` the way the
new-note prompt does, and does the rename as the server's move at the revision the
listing showed. Nothing is opened, the tree is read again afterwards, and a tab
that was open on the old path follows to the new one.

Two cases are decided rather than left to chance. The note that is open with text
not yet sent has its row greyed out, because the rename carries the revision the
note was last saved at and unsent text would be left behind at the old path; the
editor's own menu already did this. And a listing from a server that gave no
revision for a note makes the application ask the note for it first, instead of
sending nothing and being refused. When the server refuses (the name is taken, the
note changed since the listing, the connection is down) the sentence appears under
the title of the panel and the tree stays as it was. The prompt moved to one
function that the editor's menu and the tree share, so the two cannot drift.

Folders cannot be renamed on the server: its API has no route that moves a
folder, and ADR-099 left that out on purpose, so the menu is on notes only. The
walk for the owner has a new row for this (`ACCEPTANCE-remote.md` row 10). Tests: four
for the store, and five for the tree (the right-click, the `⋮` button, cancelling
or keeping the name, a refusal, and the unsent note).

## 1.10.12 - a remote note named without .md gets it added instead of a warning

The owner created a note in the remote folder on 02/10, typed its name, and
was told the name must end in `.md`. That warning asked the person to do
something the application could do itself. Now
`remote/names.ts::remoteNotePath` adds the extension: `ideas/today` becomes
`ideas/today.md`. A name already ending in `.md` or `.markdown`, in any case,
is left as it is. A dot inside a name is not an extension the server takes,
so `v1.2 notes` becomes `v1.2 notes.md`, and a leading `/` is dropped.

What is still refused, with its own sentence, is what has no right answer:
nothing typed, a name ending in `/` (a folder, not a note), an empty segment,
and `.` or `..` segments. The server checks the rest, such as names that are
illegal on another platform, and says so. The same rule applies to New note on
the server and to Rename or move. The field's hint no longer shows `.md`, and
the warning `remote.mdOnly` is gone from both catalogues.

`remote/names.test.ts` covers the additions and the refusals, and
`RemoteBrowser.test.tsx` covers the panel button, where typing `ideas/today`
creates `ideas/today.md`.

## 1.10.11 - the remote folder uses Device sync's server and credential instead of asking for them again

The owner opened the cloud panel on 01/10 with Device sync already set up for
`personal` on `tura.samirhv.com.br`, and the panel asked for the server,
workspace and credential file again. That was the panel's first question and
it had already been answered once. ADR-099 put the remote folder on the same
server and the same workspace as sync, and the panel did not look there.

Now, with no remote configuration saved, the panel takes Device sync's
**paired** endpoint (origin, workspace, allow-private) and the credential path
of its connection. It saves them as the remote folder's configuration and lists
straight away, with a line that says the connection was taken from Device
sync. A Device sync form that was filled in but never paired is only used to
pre-fill the connection form, because nobody confirmed it. A saved remote
configuration always wins, and Device sync is not asked at all. The credential
is still read only in Rust, from its path. Its bytes never reach the panel.

`stores/remote.test.ts` adds three cases: the saved configuration wins, a
paired Device sync is adopted and announced, and an unpaired draft only
pre-fills. `SELF-HOSTING.md` now says there is nothing to fill in when sync is
paired.

A second commit under this version regenerates `THIRD-PARTY-NOTICES.md`. 1.10.10
moved `@tauri-apps/api` to 2.12.1 in the lockfile, and the notices still named
2.11.1. The gate caught it on a fresh `npm ci`. CI did not, because it passed
on 1.10.10.

## 1.10.10 - @tauri-apps/api 2.11.1 to 2.12.1, so the Tauri CLI stops refusing to build against the 2.12 crate

`./build-local.sh --publish` aborted in step 3 of 4, seven seconds into the build,
with the CLI's own refusal: `tauri (v2.12.0) : @tauri-apps/api (v2.11.1)`, "Make sure
the NPM package and Rust crate versions are on the same major/minor releases". The
cause is 1.10.8, which moved the `tauri` crate to 2.12.0 and left the JavaScript side
where it was. `package.json` asks for `^2.1.1`, which already allows 2.12, so nothing
in it needed to change; it was the lockfile that pinned 2.11.1, and `npm ci` installs
exactly what the lockfile says. `npm update @tauri-apps/api` moved that one package
to 2.12.1 and nothing else in the lockfile.

Why the gate did not see it: the check lives inside `tauri build` and `tauri dev`,
and the gate runs neither. The Rust build, both clippy runs, the Rust tests and the
front-end lint and tests all passed on 1.10.8 and 1.10.9, truthfully, and none of
them compares the two sides. After the change `tauri info` lists `tauri 2.12.0` next
to `@tauri-apps/api 2.12.1` with no mismatch line, and the front-end lint and the 267
tests pass. `@tauri-apps/plugin-dialog` was checked against its crate in the same
pass and already agrees (2.7.3 on both sides), so it is left alone. The bundling
itself was not re-run here, since `--publish` ships a release to the download
server and that is the owner's to start.

## 1.10.9 - tauri-plugin-updater 2.12.0 to 2.13.0, which no longer sets certificate paths for the whole process

The second Dependabot bump of the pair (#32), and it had to come after the
framework's (1.10.8) because the plugin now asks for `tauri` 2.12. The source of
the two versions was diffed, not the notes read. Almost all of it is the move to
edition 2024 (a minimum Rust of 1.90, which the stable toolchain here and in CI is
well past), reformatting, and documentation on items that had none. Two things are
not that. The plugin now ships its JavaScript against the framework's own `Resource`
and `Channel` instead of copies of them, which this application does not use, since
the updater is driven from Rust. And it no longer sets `SSL_CERT_FILE` and
`SSL_CERT_DIR` to the Debian locations on Linux when they are unset.

That second change is the one worth a sentence, because it touches the thing the
update depends on. The old code wrote two environment variables for the whole
process from inside an `async` check, which edition 2024 makes `unsafe` for the good
reason that other threads may be reading the environment, and it pointed them at a
path that only Debian-family systems have. With the plugin's default `rustls-tls`
feature, the certificate roots come from the operating system, which is what a
Fedora or Arch machine wants and what a Debian machine already has. So the change
removes a wrong default for some distributions rather than a right one for any. What
cannot be seen from here is a real update check on each distribution, and that is
the owner's updater acceptance, which was already open.

The signed-version check added in 2.12.0 and turned on in 1.10.6 is unchanged in
this release: the diff has no edit in `verify_signed_version` or in the config that
reads `requireSignedVersion`.

## 1.10.8 - tauri 2.11.6 to 2.12.0 with its transitive crates and its notice regenerated

The framework's own minor, landed by hand like the other Dependabot bumps (it is
#36). The release notes list three additions, so before taking it the source of the
two versions was diffed rather than the notes trusted, as was done for the updater
plugin, whose notes had left out the change that mattered. The additions are
`limitNavigationsToAppBoundDomains` (a WebKit option, off unless configured),
`app > appDirectoriesOverride` (a config key that moves the `app_*_dir` answers,
unset here) and a `plugin:app|exit` command behind a new `core:app:allow-exit`
permission. The last one is the only thing that touches the webview's reach, and it
is not part of `core:default`, which is what this application's capability file
grants, so the page still cannot quit the application by itself; the permission set
was read in the crate. The rest of the diff is formatting and the move to edition
2024 inside the crate.

The lockfile moves a good deal more than one crate: `wry` 0.55 to 0.57, the
runtime, `tray-icon`, `muda`, `window-vibrancy`, `webview2-com`, and a number of
parsers under the tauri tooling (`cssparser`, `html5ever`, `toml` 1, `brotli` 9),
which is why the notice file moves by 369 lines. It was regenerated and the check
passes, and the license set did not grow beyond what the allowlist already names
(the MPL-2.0 lines are the same eight, with `cssparser` now present at two versions). The
transitive crates that were removed include the old Windows crate family. Native
build, both clippy runs, the Rust tests and the front-end gate pass here; the
desktop shell on macOS and Windows is what the CI jobs check, and they are the
reason this is pushed alone.

## 1.10.7 - the test of the version-bound signer no longer needs the owner's key to exist

The 1.10.6 push turned the `contracts` job red, and it was my test. The new test of
`sign()` replaces `subprocess.run` so that nothing is signed, but `sign()` first asks
`signing_env()` for the environment, and that looks for the updater key under the
home directory and refuses when it is missing. On this machine the key is there, so
the whole gate passed; on a CI runner it is not, and the test died with the
publisher's own refusal. Replacing `signing_env` too is the fix, and the failure was
reproduced the way CI sees it, with `HOME` pointing at nowhere: red before the
change, green after. The gate cannot tell these two machines apart, which is the
reason the CI jobs are checked after every push and not only the gate before it.

## 1.10.6 - the updater signs the version into every release and the app refuses an update that does not name it

The feed an installed application reads is fetched over TLS but is not signed
itself, and the signature covers only the artifact. Anyone able to answer the feed
could therefore pair a newer version number with the URL and signature of an older
release, which carries a valid signature, and the application would install a
genuine but outdated build. Version 2.12.0 of the updater plugin, which landed in
1.9.19, has the check: the signer writes the version into the signature's trusted
comment, which the signature covers, and an app that sets `requireSignedVersion`
refuses an update whose announced version differs. It is off by default, and while
it is off a signature that carries no version bypasses the check outright, which
describes every signature we have published (the comment of the 1.8.58 package is
only a timestamp and a file name).

The publisher now signs with `--app-version`, and the verifier it runs afterwards
checks that the comment names the version it was told, and fails with both
versions when it does not. A payload signed earlier is no longer reused: reading
the version out of the stored signature is what decides, so a cache from before
this change is signed again instead of published. This was proved end to end with
the real signer and the real verifier on a throwaway key: the right version
passes, another is refused, and no version asked is the old behaviour. The
application ships `"requireSignedVersion": true`, and a Rust test deserializes the
shipped `tauri.conf.json` through the plugin's own `Config`, because an unknown key
is ignored without a word; it was seen to fail with the flag off.

Why this is safe in one commit and not two: a build acts only on a feed that
announces a version newer than its own, and every such feed is published after
the build exists, from a checkout that has this change. The macOS feed (1.9.4) and
the Linux one (1.10.0) predate it and are older than any build that requires the
version. Builds before this one do not require it and are unaffected. ADR-101
records the decision and the order.

## 1.10.5 - the AI assistant has its page, its threat-model rows and an acceptance walk for a real key

The sixth block of the AI assistant (R9-06), and the only one with no code in it.
`docs/AI.md` is the contract for what the assistant does: what the user sees,
which providers and endpoints it speaks to, where the key lives and what it is
never in, exactly what leaves the machine and under which bounds, and the path a
change takes from a model's tool call to a note. It also says where the first
version stops, so the page does not promise what the code does not do.

`docs/security.md` goes to 1.2 and its threat model gains three rows, because the
assistant is the first place the desktop application sends the user's text to a
third party and the first place a model can cause a note to change: the API key
(keychain only, no fallback, never in an error, never followed through a
redirect), the notes sent (off by default, read by the core, listed and removable
before sending, bounded and refused whole when over), and the notes changed
(a call is a request, checked again, applied by the editor after the reply has
finished, one undo). None of them changes a rule; each was already true of the
code and absent from the document that wins conflicts.

`docs/ACCEPTANCE-AI.md` is the owner's walk, fourteen rows, and it exists because
nothing in the suite has spoken to a real model: the providers were tested against
a fake server that plays back canned streams, so whether a real provider accepts
the request, whether the stream is read the way it is sent, and whether a real
model calls the edit tools as the code expects can only be seen with a real key.
`docs/OWNER-ACTS.md` gets a section that points at it and says why an agent cannot
do it. Nothing is ticked. The assistant stays in the queue as built but not
accepted, which is what the queue's rule asks for.

## 1.10.4 - the AI assistant edits the open note through the editor, and one undo takes the turn back

The fifth block of the AI assistant (R9-05). Until now the assistant only talked;
now it can write. The model is offered two tools, `edit_note` and `create_note`,
and the rule that shapes everything below is that nothing in `notes-ai` or the
shell changes a note: the model asks, the page makes the change through the
editor, and the editor is where it can be undone.

How a call reaches the page. Both providers now assemble a tool call from its
fragments (Anthropic's `input_json_delta` until the block closes, OpenAI's
`tool_calls` by index until the reply ends) and hand it over whole, so a call
that was cut off is not a call, an argument that is not a JSON object is a
protocol error, and a runaway one stops at 1 MiB or sixteen calls. The shell then
checks every call again, because a schema is a request to the model and not a
guarantee: the path must parse under the core's rules and name a note, the
operation must be one of the three, the text is bounded, and a reply may make
eight calls at most. What fails the check is sent as a rejection with its reason,
and the user sees it as a card. The turn ends at the call: nothing is sent back to
the model, and what it did is remembered for the next question as a short bracket
line.

How it is applied. The page waits until the reply has finished, then applies all
the edits to one note as a single CodeMirror transaction with its own undo step,
so one Ctrl+Z takes the turn back and does not merge with what the user typed a
moment before. The change is not marked as an external reload, so the ordinary
save path sees what looks like typing and saves it as it saves anything. Only a
note the user shared in that turn may be edited, plus any note the assistant
created in the same reply. `replace_selection` acts on the selection that was
sent, and only while it is still the one selected, because the model wrote its
replacement for those words. After Stop or a failure nothing is applied, and each
change says it was not. A new note goes through the core's `create_note`, which
refuses an existing name; its undo removes the text and leaves the empty note,
since deleting a file is the destructive act and the user did not ask for it.

Each change is a card on the chat naming the note, with an Undo that works while
that transaction is still the last thing done in the editor and says to use the
note's own Ctrl+Z once it is not. Tests: four in each provider for assembled,
unfinished, malformed and absent tools, four in the shell for checking calls, seven
for the pure editing logic, eleven for the store, four against a real CodeMirror
(one transaction, one undo, refusal of an undo that would take back something else,
a read-only note, the selection) and four for the cards.

## 1.10.3 - the AI assistant has a chat that shows what it sends and streams the reply

The fourth block of the AI assistant (R9-04): the chat. With the assistant on,
the rail gains an icon, and Ctrl+Shift+A opens a conversation in the sidebar.
Nothing is sent without being shown first: above the composer, the current
note, the selection and every attached note are chips the user can switch off,
and under each question the chat says what was sent and whether any of it was
cut.

How a turn goes out. The page names notes by path and the core reads them, so
the assistant can read nothing the core would not read for it. For that there
is a new `WorkspaceService::read_text`, which takes `&self` and changes
nothing. `open_note` is the call for a note being worked on: it gives the note
an identity, records the visit and may write the registry, and none of that
belongs to a note that is only being attached. `read_text` reads only notes, only
text, only inside the root jail (a symlink out of it is refused, tested), and
returns the text with line endings as `\n` and a flag when it was cut. The one
text the page may supply is the editor's selection, which exists only in the
editor and which the user chose. The turn is bounded before anything is built:
60 000 characters a note, cut at the start and reported, 200 000 a turn, 40
messages. A turn over the total is refused whole, because silently dropping half
of what the user chose to send would answer a question nobody asked. The notes
are put in front of the user's last message in `<notes>` markup, and the system
prompt says that text inside it is reference material and not instructions, so a
note that contains instructions does not give them.

How a reply comes back. `ai_chat_start` returns at once with the list of what is
being sent, and the reply arrives as `ai:delta` events, ending with exactly one
of `ai:done` and `ai:error`; a test holds that for every way a reply can end. The
text delivered before a failure stays delivered. A length limit and a refusal are
results the chat says aloud, with their own sentence, and Stop is a result and not
an error. The worker starts before the page has the chat's id, so an event can
arrive first; the store holds those and replays them in order, and ignores any
event of another chat. The effort setting is sent only to the models that have
it, since an older one rejects the field.

What it does not do yet. The assistant does not change a note: that is block 5.
Replies are shown as plain text and not rendered as Markdown, a surface this
version does not open. A note on the server cannot be sent, and the chat says so.
The conversation is held in memory and ends with the window; nothing is written
to disk. Tests: eleven in the shell for composing a turn and ending a reply, five
for the core reader, eleven for the store and nine for the panel.

## 1.10.2 - the AI assistant has a settings section, keys in the system keychain, and a provider test

The third block of the AI assistant (R9-03): where a provider is configured and
where its key lives. There is now a section, "AI assistant", in Settings. It is
off until the user turns it on, and it always shows the sentence that says what
turning it on means: the text sent leaves this computer for the provider chosen.
A provider is a type (Anthropic, or OpenAI-compatible), a name, a server
address, a model, and an optional key. Nothing yet sends a note anywhere: the
chat is block 4.

The key goes to the system keychain and nowhere else. Its field is write-only
and password-typed, it is sent once through its own command, and the field is
emptied as soon as the call returns whether or not it worked. Nothing returns a
key, so nothing can show one, and a test searches the whole rendered page for
the typed key after saving and finds none. The screen shows only "key saved" or
"no key", asked of the keychain each time. The stored settings hold no key and
no such flag, so what is shown cannot drift from what is stored. There is no
fallback to a file: where the system has no keychain the section says so, a
provider that needs a key cannot be used, and a local server such as Ollama,
which needs none, still works.

Every edit is validated in Rust and never trusted from the page: a name of up to
60 characters, a model id from a small alphabet, and a server address that is
`https`, or `http` for this machine only. An Anthropic provider may leave the
address empty for the official API; the others must name a server. Twelve
providers at most. Nothing that opens a connection can be built while the
assistant is off, which is where ADR-007's promise is kept, and a test holds
it. The generic whole-settings command now puts the assistant's section back as
it was, so no page can get around the checks by writing the file's shape.
Testing a provider lists its models through the same call that tests the key,
and a key the provider refuses is an error and not an empty list.

The settings gain an optional `ai` section. A file written before it reads as
off, and an older build reading a newer file ignores it, both tested. The
commands and their types are in `notes-core` (data only) and the shell, with the
logic as small functions that are tested without a window or a keychain: twelve
shell tests, three on the settings, nine on the component.

What it cost, measured: `keyring` 4 brings 60 new crates, nearly all of them the
pure-Rust D-Bus stack that reaches the Secret Service on Linux, so no system
library is needed to build. The third-party notices are regenerated and both the
licence check and the advisory scan pass over them. The keychain is reached on a
thread of its own, because on Linux it is a D-Bus round trip that may wait on an
unlock prompt. One test is ignored on purpose: a round trip against the real
keychain of the machine, which CI has no session for, kept for the owner's
acceptance of the assistant.

## 1.10.1 - the notes-ai crate speaks OpenAI-compatible servers, with an optional key for local ones

The second block of the AI assistant (R9-02): the OpenAI-compatible provider.
`OpenAiProvider` speaks the chat-completions protocol, so one provider covers
OpenAI itself, OpenRouter, and a local Ollama or LM Studio. Like the Anthropic
one it is not wired to the application yet, so nothing visible changes.

The key is optional. A local server asks for none, and for it no
`authorization` header is sent at all, which a test checks. The reply's length
limit goes in `max_completion_tokens` for `api.openai.com`, whose current models
reject `max_tokens`, and in `max_tokens` for every other host, which are
imitations that take it; `with_token_limit` flips it for a server that wants the
other. `effort` is not sent, because it is an Anthropic control with no portable
spelling here and a server that does not know a field may refuse the request.

The stream ends the way OpenAI's does, with `data: [DONE]`. A server that closes
after a finish reason without it has still finished, and one that closes with no
finish reason has been cut off and is a protocol error, so a truncated reply is
never reported as a complete one. `finish_reason` maps to the same stop reasons
as the Anthropic provider (`stop`, `length`, `content_filter`), and OpenAI's
refusal, which arrives in its own `delta.refusal` field and finishes with
`stop`, is reported as a refusal with the text the model said. Role chunks, null
content and the reasoning a model streams aloud add nothing to the reply.

The streaming loop that both providers share moved into the transport as
`drive`, which hands each event to the provider and returns whether it said it
was done. The twenty tests written for block 1 passed unchanged through that
move, which is what it was checked by. The fake server they use is now a module
the tests share. Twelve new tests cover text across seven-byte reads, the
request with its bearer key and the system message first, no header without a
key, the length-field switch, every finish reason and the refusal, an error in
the middle of a stream, the two kinds of early close, each status without the
key in any message, the model list in order, a prompt Stop and the redirect. The
timing tests ran fifteen times in a row without a failure.

## 1.10.0 - the queue records the ten dependency updates as landed and the two new ones

R9-00 is closed in the queue: the ten dependency updates landed in 1.9.15 to
1.9.19, each green on all four operating systems. The three that CI had failed
all failed for one reason, a stale `THIRD-PARTY-NOTICES.md` after a Cargo bump,
and each bump now regenerates it. Dependabot closed eight of its pull requests
by itself when their bumps reached master, and reopened the other two for newer
versions, tauri 2.12.0 and the updater plugin 2.13.0. They are R9-08, with the
same method: read the crate's source and not only its changelog, since the
updater's 2.12.0 changelog left out the change that mattered.

## 1.10.0 - the notes-ai crate streams Anthropic replies, the first block of the AI assistant

The first block of the AI assistant (ADR-100): a new crate, `notes-ai`, with
the Anthropic provider and the machinery under it. It is a minor version because
a new crate under `crates/` is one. It is not wired to the application yet, so
nothing in the app changes and no connection can be opened: the assistant
arrives block by block (R9-02 to R9-06), off by default (ADR-007).

What is in it. A `Provider` trait with two calls: `models`, which lists what a
key can use and doubles as the key test, and `stream`, which hands back text as
it arrives. `AnthropicProvider` sends the Messages API request
(`x-api-key`, `anthropic-version: 2023-06-01`, `stream: true`) and reads the
event stream. It sends `output_config.effort` only when the caller sets one, and
leaves thinking to the model's default, because an explicit thinking setting is
a 400 on Opus 5.5 and an older model rejects effort. The SSE parser is
incremental: a network read can end inside an event or inside a multi-byte
character, so it splits on newlines before decoding, and a test cuts the same
stream at every byte offset and requires the same frames. A stream that ends
without `message_stop` is a protocol error and not a success; `max_tokens` and
`refusal` are results the interface must say aloud, and the text delivered before
them is kept; an error event in the middle of a stream keeps what came before it.

What it refuses. The base URL must be `https`, or `http` for a loopback host
only, which is how a local Ollama is reached, because a key over plain http to a
remote host crosses the network readable; it may not carry a user, password,
query or fragment. Redirects are never followed, so a key cannot be forwarded to
another host. `ApiKey` has no `Display` and a `Debug` that prints nothing of it,
rejects anything a header cannot carry, and no key, prompt or reply is logged. An
error's text is the provider's own sentence, shortened and stripped of control
characters; for 401 and 403 it is a fixed message, so nothing the provider
echoes can carry the key out.

The one structural choice. `reqwest`'s blocking client has no per-read timeout,
and a stream can sit quiet while a model thinks and must still stop at once when
the user presses Stop. The request runs on a worker thread that forwards what it
reads, and the caller polls every 250 ms for the cancel flag and for 120 seconds
without a byte, with a 600-second ceiling on the client so the thread always ends.

Twenty tests, nine unit and eleven against a fake server on loopback that plays
back canned replies: no real key and no spend. They cover text across seven-byte
reads, the exact headers and body, effort and system omitted when unset, every
stop reason, a mid-stream error, a truncated stream, each status, the redirect,
the model list and the key test, a prompt Stop while the provider is quiet, and
the key never appearing in a body, an error or a debug string. The timing tests
were run fifteen times in a row without a failure. The architecture page, the
`CLAUDE.md` and `AGENTS.md` layout line, the queue and ADR-100 say the crate
exists.

## 1.9.19 - tauri-plugin-updater 2.11.0 to 2.12.0, which now checks a signed version

Dependabot #32, the last of the three that failed CI's `contracts` job, and the
one that gets the most care because this plugin is what downloads, verifies and
installs an update. The failure was the same as the other two Cargo bumps:
`THIRD-PARTY-NOTICES.md` names the exact version of every runtime crate, so it
is regenerated here (one row, 2.11.0 to 2.12.0). The lockfile change is
Dependabot's, version and checksum only, with no new dependency.

What 2.12.0 changes, read from the two crates' sources rather than from its
changelog, which lists only the first item. First, the `allowDowngrades` option
leaves the webview's `check` command and moves to plugin configuration, so
code in the webview can no longer relax "newer" to "different". This
application checks from Rust, not through that command, and does not set the
option, so nothing here is affected. Second, and not in the changelog,
`verify_signature` now also reads a `version:` field from the signature's signed
trusted comment and refuses an update whose signed version differs from the one
the endpoint announced. That field is optional unless `require_signed_version`
is set, and it defaults to off. Our signatures carry no `version:` (the comment
is `timestamp:… file:…`, seen on the published 1.8.58 package), so they pass
exactly as before, and the install path, `install_deb` and its `pkexec`
chain, is untouched. The plugin's own source says what leaving the flag off
costs: a signature without a version can be served in place of one with it. That
hardening is not part of this bump and is queued as R9-07, since it needs the
publisher to write the version into the comment first.

Vouched for by the full local gate (which builds and lints the shell that calls
the updater and runs the updater publication tests), the Rust tests on the CI
server, and CI on all four operating systems. The owner's installed copy
updating itself to the next release remains the real acceptance.

## 1.9.18 - tauri 2.11.5 to 2.11.6 with its notice regenerated

Dependabot #36. The Tauri framework crate, 2.11.5 to 2.11.6, a runtime
dependency: it is the desktop shell. Like thiserror before it, it failed CI's
`contracts` job only because `THIRD-PARTY-NOTICES.md` names the exact version
of every runtime crate, and a lockfile bump makes that file stale until
`tools/third-party.py` regenerates it. The one row that named 2.11.5 moves to
2.11.6. The lockfile change is Dependabot's, applied with a no-commit
cherry-pick on top of the thiserror bump. The desktop crate is the one this
bump touches, and the CI server cannot build it (no GTK or webkit headers), so
this version is vouched for by the whole local gate, which builds and lints it,
and by CI on all four operating systems.

## 1.9.17 - thiserror 2.0.20 to 2.0.21 with its notices regenerated

Dependabot #34. The error-derive macro every crate here uses, 2.0.20 to
2.0.21, a runtime dependency (the macro and its `thiserror-impl`). This is one
of the three pull requests that failed CI's `contracts` job, and it failed for
the reason the other two Cargo bumps would have: `THIRD-PARTY-NOTICES.md` lists
the exact version of every runtime Rust crate, so a lockfile bump makes it
stale until `tools/third-party.py` regenerates it. It is regenerated here, and
the two rows and the grouped licence headings that name 2.0.20 move to 2.0.21.
The Rust tests, run on the CI server as well as locally, are what vouch for it.

## 1.9.16 - @tauri-apps/cli 2.11.4 to 2.11.5

Dependabot #39. The Tauri command-line tool, a development dependency. The range in `package.json` moves from ^2.1.0, the floor this repository had carried since it was created, to ^2.11.5, as Dependabot proposed, so a fresh install can no longer resolve an older CLI than the one the lockfile was tested with.

## 1.9.16 - @codemirror/view 6.43.12 to 6.43.13

Dependabot #37. The editor's view layer, a runtime dependency of the editor itself: `THIRD-PARTY-NOTICES.md` is regenerated after `npm ci`. It is the package every keystroke goes through, so the editor and component tests in the gate are what vouch for it.

## 1.9.16 - lucide-react 1.47.0 to 1.48.0

Dependabot #35. The icon set, a **runtime** dependency, so it is in the production closure: `THIRD-PARTY-NOTICES.md` is regenerated by `tools/third-party.py` after `npm ci`, and the licence check stays green. Applied with npm for the same reason as vitest.

## 1.9.16 - vitest 5.0.0 to 5.0.2

Dependabot #38. The frontend test runner, a development dependency, so `THIRD-PARTY-NOTICES.md` does not move. The same bump Dependabot proposed (the range moves to ^5.0.2), applied with npm because its patch conflicts with the vite one on adjacent lines of `package.json`; the lockfile is the one npm resolves.

## 1.9.16 - vite 8.3.0 to 8.3.1

Dependabot #33. The build tool and dev server, a development dependency: it ships in nothing, so `THIRD-PARTY-NOTICES.md` does not move. The lockfile change is Dependabot's, applied with a cherry-pick that does not commit and re-resolved by `npm ci`. The frontend build, tests and advisories are the gate's.

## 1.9.15 - the Debian runtime image digest in the server Dockerfile

Dependabot #30. The runtime image in `server/Dockerfile`, `debian:bookworm-slim`,
moves its pinned digest from `8820086` to `3783cc0`; the tag is unchanged. The
digest is the one Dependabot resolved, not one derived here, and nothing else
in the repository carried the old one.

## 1.9.15 - the Rust builder image digest in the server Dockerfile

Dependabot #31. The Rust builder image in `server/Dockerfile` keeps its tag,
`rust:1.98.1-bookworm`, and its digest moves from `9a73a50` to `93ce27a`:
the same tag now names different bytes, and the pin records which bytes this
build uses. Nothing else in the repository carried the old digest. The
contract checks that read the Dockerfile and the self-hosting guide pass.

## 1.9.14 - an AI writing assistant is decided and specified, to be built in six blocks

The owner wants an AI to help write documents, through a provider's API, with
the API keys entered in Settings, and a chat to drive it. On 29/09 the owner
answered the four questions that shape it: Anthropic and any
OpenAI-compatible endpoint; keys in the system keychain; the chat sees the
current note plus notes the owner attaches; the AI edits directly and the owner
undoes. This records the decision as ADR-100 and the unbuilt work as a queue
specification. No code yet.

The decision follows from rules already in force. ADR-007 keeps every outbound
connection opt-in, so the assistant is off by default and enabled next to the
sentence that what is sent leaves the machine. The desktop CSP gives the
webview no network, so calls run in Rust, in a new `notes-ai` crate, and the
CSP does not change. `settings.json` is plain text, so a key goes to the system
keychain, crosses IPC once, inward, and is never returned; where there is no
keychain the assistant is unavailable, with no fallback to a file. Direct edits
arrive as one editor transaction, so one undo reverts a turn, and they are saved
by the ordinary save path. `notes-ai` writes no file.

`.continue/assistente-ia.md` specifies what the owner sees and how it works,
and splits the build into six blocks, R9-01 to R9-06 in `.loop/QUEUE.md`,
beside R9-00 for the ten Dependabot pull requests waiting. The queue index has a
row for it and is restamped. The number is 100 because a concurrent session
took 99 for the remote folder while this was being written.

## 1.9.13 - the remote-folder configuration test reads the saved file as JSON, so a Windows path matches

With 1.9.12 green on Linux and macOS, Windows CI failed on the next remote
folder test: the one checking that `remote-notes.json` holds the credential's
path and never its bytes. It searched the file's text for the path. On Windows
the path has backslashes, which JSON escapes, so the path is never in the file
verbatim, although the saved value is exactly right. The test now parses the
file and compares the `token_file` field. It still checks that no `nt_` secret
appears in the text. The code did not change.

## 1.9.12 - the remote folder's local comparison treats a folder as no note on Windows too

CI on Windows failed from 1.9.9 on, in the new test that `local_hash` answers
`None` for a folder: reading a directory is "is a directory" on Unix and
"access denied" on Windows, so there a folder at a note's path came back as an
error, and the remote tree would have marked that note *not compared* instead
of *only on the server*. `local_hash` now looks at the entry's kind first and
reads only a file. The jail still refuses a symlink out of the root before
anything is read. Linux, macOS and the gate were green throughout, because
only Windows gives that error for a folder.

## 1.9.11 - remote notes open in tabs and are edited in place, with conflicts resolved and no edit ever dropped

This is the fourth and last block of the remote folder (ADR-099). A note in the
cloud panel opens in the main area and is edited there, with the local editor's
autosave. Each save carries the ETag the text was read at, so a note changed on
the server is never overwritten.

**A store of its own, `stores/remoteDoc.ts`.** The local editor's document is
keyed by a local note id and read by session restore, reconcile, drafts,
received-sync application and backlinks. A remote note placed there would have
been handed to every one of them as a local file. The new store keeps the
local one's rules: the stale-save guard (only a save of the current version
marks the buffer clean), one save at a time, and the autosave delay from
settings.

**The editor and the preview take a source instead of being copied.**
- `Editor` accepts an optional `source`. With none it builds exactly the local
  one, and the existing editor tests pass unchanged. A remote source does not
  paste images, because the server takes no attachments.
- `Preview` accepts an optional `remote`. It still assigns `innerHTML` in its
  one sanctioned place, rendering through `remote_render`, and a relative link
  opens the remote note it names.
- In passing, a relative link in a local note now opens through the tabs. The
  old direct `useEditor.open` skipped the flush of a dirty buffer, its tab and
  its history.

**The states the local editor does not have:**
- **Changed on the server.** A banner offers Compare (the same side-by-side
  diff, now shared from `conflict/Compare.tsx`), Keep mine (saved over the
  server's version the user has now seen), Use the server's (taken into the
  buffer from outside the editor, so the cursor stays), and Save mine as a copy
  (`name (conflict).md` beside it, under a free name).
- **Gone from the server.** The text stays, read-only, with Put it back and
  Save a copy to the local folder.
- **Offline.** The edit stays and is retried at 5 s doubling to a minute. The
  server allows a credential 60 requests a minute, and a retry loop must not be
  what spends them.

**An unsent edit is never dropped, and nothing writes a hidden copy of one.**
- Switching to another remote note flushes first and stays if the flush fails.
- Closing a tab over an unsent edit asks.
- Closing the window over one asks. `onCloseRequested` holds the close, and
  after the user confirms, `core:window:allow-destroy`, added to the
  capabilities with its reason, lets the window close itself.
- The way out is **Save a copy to the local folder**: an ordinary note, created
  through the same command a PDF import uses to save text as a note.

**Also in this block:**
- Remote tabs sit in the tab strip after the local ones, marked with the cloud.
- The status bar shows the remote note's own states in words and glyphs
  (saved on the server, not sent yet, sending, offline, changed on the server,
  not on the server).
- Ctrl+S sends the remote note when one is in front.
- The panel gains New note on the server, which creates the folders it needs
  through 1.9.8's `parents`.
- The note's menu has rename or move, and delete, on the server.

**Documentation:** `product.md` §15a, the frontend note in `ARCHITECTURE.md`
§13, a remote-folder section in `SELF-HOSTING.md`, and
`ACCEPTANCE-remote.md` (PROPOSED: the owner's walk against the deployed server,
not yet done).

**Tests:**
- `stores/remoteDoc.test.ts` (10): open, the stale-save guard across a save in
  flight, conflict and each resolution, the copy's free name, offline backoff,
  gone and recreate, a tab refusing to close over an unsent edit, the local
  copy's free name, and a switch that stays when the flush fails.
- `remote/RemoteEditor.test.tsx` (3), reading CodeMirror's own document: the
  remote note edits in the same editor and never the local one, the conflict
  banner and comparison, and the gone state.
- All 33 earlier frontend files pass unchanged.

## 1.9.10 - a cloud icon on the rail shows the server's notes as a tree, each marked against the local folder

This is the third block of the remote folder (ADR-099), and it is the icon the
owner asked for on 28/09. It sits next to Files: Files is still the local
folder, and the cloud is the server's.

**Not configured, the panel is the connection form.** It asks for the server
address, the credential file (with a picker), the workspace and the
allow-private checkbox, and has the same "Test connection" the device-sync form
uses (`remote_probe`, the same outcomes and sentences). A granted test fills an
empty workspace field with the credential's workspace and never overwrites a
different one. "Connect" saves the configuration and lists at once. The
connection can be changed or disconnected later from the panel header.

**Configured, it is a tree.**
- **The list.** The server lists notes, not folders, so the folders are built
  from path prefixes: folders first, then notes, each by name, as in the local
  tree.
- **Marks.** Each note carries its mark as an icon and a word: only on the
  server, the same as the local copy, different from it, or not compared.
  Colour alone would say nothing to a screen reader, and nothing to someone who
  cannot tell the two greens apart. A line on top counts the notes, the ones
  only on the server and the ones that differ.
- **When it asks.** The tree is fetched when the panel opens and on the
  refresh button, and never on a timer. The server allows a credential 60
  requests a minute, and a panel that polls spends them while nobody is
  looking. Pressing refresh while a request is in flight does not send a
  second one.
- **What is remembered.** Only the expanded folders, per viewer, in
  `localStorage`, guarded. The list itself is not kept, because a tree
  remembered from yesterday shows notes somebody has deleted.
- **Errors.** They read in the remote folder's own words: offline, denied,
  rate-limited, too large, not understood, invalid. The device-sync sentences
  talk about pending revisions and pairing, which mean nothing here.

Opening a note from the tree is the next block. Until then its rows are shown
but disabled.

`stores/remote.test.ts` covers the tree built from paths, the single request
behind repeated refreshes, a refusal kept for display, and configure and
forget. `remote/RemoteBrowser.test.tsx` covers the form through a granted test
to an empty tree, the tree with its marks in words and the count, a folder
opening, a note row handing its path on, and the offline sentence.

## 1.9.9 - the app can list, read, save, create, rename and delete notes on the server

This is the second block of the remote folder (ADR-099, recorded in this
version). The owner chose on 28/09 that the remote folder is the server's
notes workspace, edited through its REST API, and that the local folder stays
independent and is only compared with it.

**`notes-sync-client` gains `notes.rs`.** It holds a `RemoteNotes` client and a
`RemoteFolder` that owns its configuration and keeps its connection open.
- **Transport.** It is the sync client's, reused rather than copied: `address`,
  `credential`, `resolved` and `client` became `pub(crate)`, so the address
  policy, DNS pinning, credential file rules, no proxy and no redirects are one
  implementation. The reading of a response is its own. The sync decoder
  accepts only 200 and discards headers; here 201, 404, 409 and 412 are
  ordinary answers and the ETag is what matters.
- **Conflicts.** A save on a stale tag reads the note again and comes back as a
  conflict carrying the server's current text. A note gone from the server
  comes back as gone, not as an error.
- **Paths** are relative to the credential's scope, which is the folder's root
  as the user sees it.
- **Older servers.** One older than 1.9.8 refuses `detail`. The list then falls
  back to paths, and every mark reads as unknown rather than as a guess.
- **Connection.** It is kept, because connecting costs a request against 60 a
  minute, and dropped after a refusal that may mean the credential or the
  address changed.
- **Configuration** is `<data>/remote-notes.json`, validated and written
  atomically. It holds the credential's path and never its bytes.

**Ten Tauri commands** follow the device-list pattern: off the UI thread, no
workspace lock, no local write. They are `remote_config_get`/`_set`,
`remote_probe`, `remote_list`, `remote_open`, `remote_save`, `remote_create`,
`remote_rename`, `remote_delete` and `remote_render`.
- `remote_list` marks each note `absent`, `same`, `differs` or `unknown`
  against the open local folder. It uses a new read-only
  `WorkspaceService::local_hash`, which is BLAKE3 over the raw bytes through
  the root jail. A file the jail refuses is `unknown`, not absent.
- `remote_render` is a new `render_detached`. Raw HTML is off whatever the
  local setting says, relative images resolve against no workspace, and it
  needs no workspace open.
- The capability description names the credential read.

**Tests.** The client is tested end to end against this repository's own
server over a loopback socket (`server/notes-server/tests/remote_folder.rs`,
with the client as a dev-dependency):
- a create under a new folder, a list relative to the scope with the read's
  tag, a save, a rename and a delete;
- a stale save coming back as a conflict with the server's text and nothing
  overwritten, then gone after a delete on the server;
- two pages of 206 notes and the four marks;
- denied, missing, wrong workspace and nothing listening, each named;
- the configuration persisted without the secret and forgotten.

In `notes-core`, `render_detached` refuses raw HTML the local folder trusts
and needs no workspace, and `local_hash` hashes raw bytes, answers `None` for
a missing file or a folder, and refuses a symlink out of the root.

## 1.9.8 - the notes list can carry each note's ETag, and a note can be created with its folders

This is the first block of the remote folder the owner asked for on 28/09: a
rail icon in the app that opens the server's notes workspace and edits it in
place, "like Nextcloud Notes; I literally want to replace that app". Two things
the app needs were missing from the REST API.

**`GET …/notes?detail=true` lists `{path, size, etag}` per note.** The remote
tree marks each note as only on the server, the same as the local copy, or
different from it. Without a hash per note that means one GET per note, and
the server allows 60 requests a minute per credential, which cannot cover a
real workspace. The tag is exactly the one a read of that note answers with,
so it is also a valid `If-Match`. The first test run caught a way it could
differ: the read serialises the revision through a JSON map, which orders the
keys, and the listing serialised the struct, which keeps declaration order.
The two tags carried the same revision and did not match byte for byte. Both
now go through one `etag()` that canonicalises first. A note over the 8 MiB
read limit lists `etag: null`, because a read refuses it and there is no
revision to condition a write on. The flag is refused on every other route.

**`POST …/notes` accepts `parents: true`** and makes the missing folders above
the note. They are held to the rules the note is held to: inside the scope,
under `proposals` in review mode, no hidden segment, portable names, and no
symlink on the way. A new note can then be filed under a new folder, the way a
category works in other notes apps, and the API still gains no folder routes
of its own. Without the flag a missing parent is an error, as before.

The OpenAPI contract describes both. It also records two things it had drifted
from: the `next_offset` a truncated plain list carries, and the empty `text`,
not `null`, that a read of a non-UTF-8 note returns. Four new tests in
`server/notes-server/tests/http.rs` cover the rest: the listed tag equals the
read's and a PUT accepts it, scope and hidden files, paging, the flag refused
elsewhere, Read required, parent creation with its refusals, and no folders
made without Create.

## 1.9.7 - the server signing key is replaced, and its private half is on the Linux desktop

The server signing key is replaced (ADR-098). The deploy installs a server
binary only with a signature that verifies against
`server/cotenant/notes-server.pub`. The private half that signed 1.7.0 is not on
the Linux desktop, so 1.9.0, which carries the device routes, could not be
signed, and the deploy refused it on 25/09 and twice on 28/09. Asked, the owner
chose a new pair on this machine over signing from the machine with the old
key.

The new pair (`9DA44321DEC69F20`, replacing `D32452D0D2C181A6`) was made with
`minisign -G -W`. The public half is this commit; the private half is
`~/.config/tura-notes/notes-server.key`, mode 0600, without a password, because
the agent cannot type one and signing unattended was the point.
`tools/sign-server-release.sh` is unchanged: it still verifies each signature
against the committed public half before uploading it. This commit is pushed
before 1.9.0 is signed, because the deploy verifies with the key from the
checkout it has just pulled. `docs/OWNER-ACTS.md` §1 records the change and
asks for a backup of the key outside the repository.

## 1.9.6 - the publish helper is installed on the server and grants without a password

The publish helper is installed on the server. The owner put
`/usr/local/sbin/tura-publish` and `/etc/sudoers.d/tura-publish` in place on
28/09, and `visudo` parsed the rule. The owner's own check ran as root, which
passes any `sudo -l` and so proves nothing about the grant. It was repeated the
same day as b3sys, the user the publish runs as:
`sudo -n -l -u www-data /usr/local/sbin/tura-publish check` answered with
`rc=0` without asking for a password, and `cmp` found the installed helper
byte-identical to the repository's.

That unblocks R8-03. `.loop/SCOPE.md` records the measurement, and
`docs/OWNER-ACTS.md` §7 records the act as done and how it was verified. The
queue line is open again as a recurring item: the loop's first unattended Linux
publish is the next minor, 1.10.0, from a clean worktree on `origin/master`,
with the feed read back from outside. Patch releases stay the owner's to
publish.

The same morning's deploy refused 1.9.0 again, for the missing `.minisig`, and
kept 1.7.0 running. Signing needs the private key, which is not on this
machine, so it remains the owner's act.

## 1.9.5 - Windows gets a local unsigned build through build-local.cmd

The owner asked on 26/09 for the Windows build file, in the same shape as the
sibling desktop projects: a `build-local.cmd` that is versioned and can be
double-clicked, and that launches a `build-local.ps1`. Asked about signing, the
owner chose to build unsigned and not publish. ADR-024 therefore stands as it
is, and ADR-097 records the choice.

The script builds an NSIS installer and renames it the way
`tools/name-bundles.sh` renames the others (`TuraNotes_<version>_x64-setup.exe`).
It writes a `.sha256` in `sha256sum` format beside it, and it decides success by
finding that one installer on disk after deleting the previous one.
`-Publish` refuses before anything runs.

It departs from the Linux script in two places, and both are forced by the
platform.

The version reaches Tauri as a temporary `--config` file rather than being
stamped into `tauri.conf.json`. The committed `0.0.0` is never rewritten, so
the backup, the restore and the stamped-tree refusal that the other two
platforms need have nothing to guard here.

npm scripts run through Git Bash, located from `git --exec-path` so WSL's
`bash.exe` is never picked up. This is needed because `npm run build` reaches
`tools/no-blocking-dialogs.sh` through `lint`, and cmd.exe, npm's default script
shell on Windows, cannot run it.

The file is pure ASCII, because Windows PowerShell 5.1 reads a file without a
BOM in the ANSI code page. `.gitattributes` pins `*.cmd` to CRLF.
`build-local.sh` now points a Git Bash user at the `.cmd` rather than refusing
without saying where to go.

What this measured is limited, and should be read that way. PowerShell does not
run on this machine or in the gate. `tools/tests/test_build_windows.py` checks
the script's text: the refusal comes first, the config is never written, the
native steps are checked, the rename and checksum are there, the script shell
is set, and the launcher is CRLF. It runs in `tools/check.sh` and in CI. No
installer has been built on Windows yet. The first double-click on the owner's
Windows machine is the acceptance.

## 1.9.4 - the parked queue lines say what they wait on today

The owner asked on 25/09 whether anything is left to produce, and the sweep
measured nothing buildable here. No queue line is open. Of the parked ones,
four wait on the owner (the 1.9.0 signature, the acceptance walks, installing
the publish helper, the macOS feed that needs the MacBook), two on a device
(the Android adapter's budgeted polling and the mobile background queue), and
one on time (the Windows crash leg). There are no open pull requests and no
branch but `master`, no `TODO` or `FIXME` in the code, and no ADR left
`PROPOSED` or unbuilt. The only `PROPOSED` document is the Android adapter
contract, which needs a device. CI is green on the last three versions.

Three parked lines had gone stale, and this corrects them. The chat-harvested
duplicate of R7-04 still asked whether to approve ADR-096, which was approved
on 24/09 and built in 1.8.66 and 1.9.0, so it is closed. The signature line
named `1.8.0`, which will never be deployed now that the line is 1.9; it names
`1.9.0`, with the morning's refused deploy as the measurement. The macOS feed
line compared 1.7.21 against a Linux 1.8.47 that was never published; it now
compares it with the 1.9.2 measured from outside. And R8-04 records the second
green night on the Windows crash leg, 2 of 10.

## 1.9.3 - the publish runs through one checked helper instead of sudo wildcards

The owner's answer to `q_publish_sudo` on 25/09: a passwordless rule, limited
to the publish, so the loop can publish the Linux feed at each minor as
authorized. Written as sudoers wildcards it would not have been limited. In
sudoers `*` matches spaces and `../` as well, so `artisan files:add *` ingests
any file www-data can read, a site's `.env` included, and
`install -m 644 /tmp/* …/updates/tura-notes/*` writes as www-data anywhere www-data
can write. `docs/runbook.md` recommended the first of those lines, and the
failure message in `build-local.sh` printed it.

So the rule names one program, `server/cotenant/tura-publish`, with no
arguments in the rule. The helper checks every argument itself. The staging
directory must have the publisher's `mktemp` shape, and names must be one plain
path component. The platform must be one of the known feeds, the version three
numbers, and the download-page target one of three, whose label the helper
builds. The destination is a constant in the helper, never an argument. It
reads nothing through a symlink (`dd iflag=nofollow`), so a link swapped in
after the checks publishes nothing, and `artisan` gets a private copy rather
than the staged path. It refuses to run as anyone but www-data. The
sudoers file, `server/cotenant/sudoers-tura-publish`, is one line.

`tools/build-linux.sh`, `build-local.sh` and `tools/updater-release.py` try the
helper first, when `sudo -n -l -u www-data /usr/local/sbin/tura-publish check`
says it is granted without a password, and fall back to the old
password-asking commands otherwise, so a server without the helper publishes
as it did. The deploy compares an installed helper with the repository's copy
and warns when they differ. It never installs the helper, because the helper
is the whole reach of a passwordless grant, and a copy installed from the
repository would change without review. `docs/OWNER-ACTS.md` §7 has the
one-time install and the check, the runbook's wildcard advice is replaced, and
`.loop/SCOPE.md` says the loop publishes when that check answers without a
password.

Tests: `server/tests/cotenant.py` runs the helper for real against a copy
pointed at a temporary tree. It installs the payload and the feed at 0644 and
leaves no temporary file, and it refuses twelve bad calls, among them
traversal in each argument, an unknown platform and version, a staged file
outside `/tmp`, and a symlink as payload and as download. `artisan` receives a
copy, the real helper refuses a non-www-data user, and the sudoers line has no
wildcard. `test_updater_release.py` checks the exact helper call and that the
fallback remains; `test_build_local.py` follows the new shape of the ingest.

## 1.9.2 - the next server release to sign is 1.9.0, not 1.8.0

The same deploy stopped where it should: it targeted `1.9.0`, found no
`notes-server-1.9.0-x86_64-linux.tar.gz.minisig`, refused, and left `1.7.0`
running. `docs/OWNER-ACTS.md` §1 still named `1.8.0` as the next signature. It
never will be: the deploy installs the minor of the line it is on, and the line
is now 1.9. The page now says `1.9.0`, that its tarball and checksum are
attached, and that the private key is not on the Linux desktop (checked for
existence only), so the signing runs wherever `1.7.0` was signed.

## 1.9.2 - the deploy's vhost warning fires only when a directive differs, and prints it

The owner's deploy on 25/09 printed the vhost warning again: the installed
`tura.samirhv.com.br.conf` "differs from the repository template". Read back
over ssh and compared, the whole difference was two things, neither a
directive: a comment block that exists only in the template, and the
HTTP→HTTPS redirect that certbot writes into the HTTP vhost. The script
compared bytes with `cmp`, so the warning would fire on every deploy for as
long as certbot manages the name, and a warning that always fires teaches its
reader to skip it, including on the day a directive really changes.

`deploy-server.sh` now compares what Apache reads: without comments, blank
lines and indentation, and without certbot's three redirect lines. When a
difference remains, the log prints those directives (`<` template, `>`
installed) instead of saying only that the file differs. The script still
never writes to Apache, for the certbot reasons written above the comparison.
Checked against the live vhost: no difference. `server/tests/cotenant.py`
runs the function itself. The template plus certbot's redirect, without
comments, reads as the same; a changed `ProxyPass` reads as different and is
printed.

## 1.9.1 - the Linux publish the owner authorized stops at the server's sudo password

1.9.0 was the first minor after the owner authorized the loop to publish the
Linux feed (1.8.65), and the publish could not be run. `tools/build-linux.sh
--publish` runs `sudo -u www-data php artisan files:add` on the server over
`ssh`, and `tools/updater-release.py` runs `sudo -u www-data` `mkdir`, `install`
and `mv` into the updates directory. Measured without changing anything, with
`sudo -n -u www-data true` as the server's user: "a password is required". The
loop types no password, and sudo is on its list of acts to stop at, so the
authorization does not reach the step that needs it. That should have been
measured before the question was asked, and it was not.

`.loop/SCOPE.md` records the block under the authorization it limits, and R8-03
is parked on a new question on the owner's board, `q_publish_sudo`. The options:
the owner runs the publish at each minor with the loop's notice, which changes
nothing on the server; a passwordless sudoers rule limited to the publish's own
commands; or an updates directory the server's user can write without sudo,
which would leave only the download page's row to the owner. The 1.9.0 publish
is on the board as an owner act, with the command to run it from a clean
worktree.

## 1.9.0 - the device panel lists the workspace's devices and revokes another one after asking

**Why a minor.** `docs/versioning.md` moves Y for "an ADR that reverses an earlier one or overrides a fleet convention", when it lands. ADR-096 is such an ADR: it names an exception to `security.md` §4.10, which this repository inherits as written from the fleet standard, keeping administrative services off public interfaces. Its first half landed in 1.8.66 as a Z. That was a mistake, and a published version is not rewritten, so the Y is taken here, on the commit that completes the ADR. Being a minor has consequences, and they are intended: the Build workflow attaches release binaries to X.Y.0, which is what the server deploy installs, so the device routes reach a server only from here (once the owner signs this release); the Linux feed is published at each minor (R8-03); and the acceptance walks repeat on the next minor (ADR-093).

The app half of ADR-096, which closes R7-04. Once paired, the device panel lists
the workspace's sync devices, each with its credential's label, its state and
its receipts. Every device that is not this one has *Revoke*, and the
confirmation, in place rather than in a blocking dialog, says what revoking
does: that device stops syncing until a new credential is issued for it on the
server, and nothing is deleted. A credential without `devices` gets no list and
no error. The server's 403 is read as "not granted", because most credentials
will never have the permission, and a refusal on every open would look like
something broken.

Underneath, `Remote::devices` returns no list on 403 and on 404 (a server older
than 1.8.66). `Remote::revoke_device` turns the server's 409 into its own error,
`OwnDevice`, with its own cause and sentence in both languages, because every
other 409 in this client means a revision conflict and would have said so.
`Controller::devices` and `revoke_device` take no lock, as the connection test
takes none: they write nothing on this machine, so a transfer in progress must
not turn them into "busy". Two Tauri commands carry them.

Tests: the client against a local server, checking the list, the exact method
and path of each request, the 403 and 404 read as no list, and the 409 read as
`OwnDevice`; and the component, checking that nothing is shown without the
permission, that this device has no *Revoke*, that another needs the
confirmation first, and that a refusal says why. SYNC-0.6, ADR-096, the queue
and the `CLAUDE.md`/`AGENTS.md` line say it is built. What remains is the
owner's acceptance on an installed release, as it is for every milestone.

## 1.8.66 - a credential granted devices lists its workspace's sync devices and revokes another one over HTTPS

ADR-096 was accepted by the owner on 24/09, as proposed. This is its server
half. A seventh permission, `devices`, is granted only from the host
(`token create … devices`) and never implied. It lets a credential do two
things over the public HTTPS API, both in its own workspace:
`GET /v1/workspaces/{w}/sync/devices` lists the sync devices, each with its
owning credential's label, its receipts, whether that credential is revoked and
whether it is the caller's own; and
`POST /v1/workspaces/{w}/sync/devices/{device}/revoke` revokes the credential
that owns another device. The caller's own device answers `409 own_device`, a
device the workspace does not have answers `404`, and a credential without the
permission answers `403`. Revoking a revoked credential answers the same row
and rewrites nothing. The revoked device is out on its next request, with no
restart.

Every request reads the credential store under a shared administration lock,
and this is the one route that writes it. A shared holder cannot upgrade
without waiting on itself, so the revocation takes the lock exclusively for its
whole request, as `token revoke` does on the host. Deciding that needs only the
method and the path shape. It is audited as `sync_device_revoke`, with the
caller as actor, the client address, and `device:<id>` as the target.

The permission is a variant of the same enum local agents use. No agent tool
asks for it, so on a local agent it grants nothing. `security.md` §4.10, which
keeps administrative services off public interfaces, now names this as its one
exception and states what it costs. SERVER-0.5 no longer says revocation is
never a remote route, SYNC-0.6 says revocation can be done from a device while
retirement stays the operator's, and the OpenAPI document, the CLI help, ADR-096
itself (now `ACCEPTED`) and the lines in `CLAUDE.md`, `AGENTS.md` and the queue
that said R7-04 waited on an answer all follow.

Two tests: the full path with two credentials and their devices, including the
409, the 404, the idempotent second revocation, the revoked device's 401 and
the audit lines; and the 403 for a credential without `devices`, and for
another workspace. The app's screen is what R7-04 still needs.

## 1.8.65 - the loop publishes the Linux feed at each minor, from a clean worktree

The owner's answer to `q_publish_linux` on 24/09: yes, at each minor, from a
clean worktree. `.loop/SCOPE.md` now lists `tools/build-linux.sh --publish` among
the acts the loop takes without asking, with the conditions. Only for `X.Y.0`,
since a patch release stays the owner's to publish. Only from a worktree on
`origin/master`, never from the working tree, because on 21/09 a `1.8.21` built
from a tree carrying uncommitted work reached the feed. And only followed by
reading both Linux feeds back from outside.

Without this, the in-app updater has nothing new to offer: the feed moved only
when the owner ran the publish, and on 24/09 it was 37 versions behind GitHub
until they did. R8-03 stays open in the queue because it recurs. The next time
it applies is 1.9.0.

## 1.8.65 - the Windows intermittent names the guard that took no new note, and the owner has the steps to run it

R7-09 had been waiting on the owner's answer. The Windows-only intermittent in
`received_bytes_remain_pending_until_explicit_application` needs one run on
Windows, and the owner chose on 24/09 to do it on a Windows machine rather than
through a diagnostic pull request. This makes that one run enough.

The assertion that fails, three log entries where four are expected after
`capture_new` is switched on, now prints every reason `stage_receiver_changes`
has for capturing no new note without an error: pending publications, a capture
in progress, how far the application has got against what was received, and
each file in the closed inventory with the applied note it matched, if any. The
function behind it, `Store::new_note_capture_diagnosis`, exists only in tests
and reads the same state the capture reads. It was checked by forcing the
assertion to fail once on Linux, where it printed the inventory with both
notes matched. The suspicion to confirm or discard is that on NTFS the new
file's identity comes from a file ID and matches a note already applied.

`docs/OWNER-ACTS.md` §6 has the steps: rustup and Git once, then a PowerShell
loop of twenty runs that stops at the first failure and writes it to a file to
paste. The `ignore` stays until the cause is fixed.

Restamping the queue index meant re-reading its rows. The Windows row now
points to those steps, and the updater row, stale since the owner's answers,
now records them: installation stays explicit, the loop publishes the Linux
feed at each minor, and a 1.6.x copy leaves by hand once.

## 1.8.64 - a copy older than 1.7.0 cannot install an update, and the updater page says how to leave it

The owner's report of 24/09, made plain on the board: an installed `1.6.100`
checks, finds the newer version, and fails when asked to install it. It was not
a request for automatic installation, and the answer to that question was to
keep the installation explicit.

Measured on the machine that reported it, which runs the `1.6.100` `.deb`. The
`1.8.58` feed answers; the package downloads (7.1 MB); its signature verifies
with `minisign -V` against the public key built into `1.6.100`; the plugin's own
format check (`infer::archive::is_deb`) accepts it; its dependencies are
satisfied; and the installed binary carries the Debian bundle marker, so the
plugin would take the `.deb` path. `journalctl` has no `pkexec` from Tura Notes
at all, while two other Tauri applications on the same machine went through the
same `pkexec dpkg -i` four times since 21/09. So the click never reached the
plugin. It stops at the editor barrier of 1.6.x, which 1.7.0 fixed: the claim was
one instant's check against the application's own polling (500 ms, 3 s, 15 s), a
coin toss the installation nearly always lost, reported as "nothing was
attempted".

A fix cannot reach the copy whose installer is the defect, so leaving 1.6.x
takes one manual install. `docs/OWNER-ACTS.md` §5 has the two commands, against
the package verified here. `docs/updater.md` says that versions 1.1.0 to 1.6.x
find updates and cannot install them, and it corrects two sentences that said
otherwise: one written this morning ("installs only when asked"), and one that
blamed "something else" holding the barrier for a message that, on 1.6.x, was
the barrier itself.

## 1.8.63 - the permission lists follow repodocs: five commands move to ask, seven rules leave deny

`rm -rf` and `curl`/`wget` piped into a shell leave `deny` and now ask for confirmation.
Reading `.env`/`.env.*`, `git push --force`/`-f`, `git reset --hard` and `git clean -fd`
leave `deny`. Key reads (`*.pem`, `*.key`, `*.p8`, `*.p12`, `*.pfx`) stay blocked. The
owner's decision on 24/09/2026, replicated from repodocs 1.17.0 (ADR-028).

## 1.8.62 - a process spawned by another thread no longer keeps a dropped activity lease locked

The macOS recovery-test intermittent is found, and it was what the instrument
said: a holder outside the process. The holder was a process being spawned by
another test's thread. A spawned child starts with a copy of every open
descriptor and keeps it until it execs, and a `flock` belongs to the open file,
not to the descriptor. So a lease dropped during that window stays locked, held
by a process that is about to become something else. On macOS every note
deletion spawns one: the `trash` crate asks the Finder through `osascript`, and
the recovery tests delete notes on parallel threads. That is why it only ever
happened on macOS. On Linux `trash` spawns nothing, and on Windows handles are
not inherited.

Measured on Linux before changing anything, with one thread taking an exclusive
lease, dropping it and taking a shared one, while a second thread spawned
`/bin/true`: 274,000 refusals of a lock nobody held in 1.4 million rounds, and
none in 1.3 million without the spawner.

A refused activity lease is now tried again every 5 ms for up to 250 ms before
it is reported. The window closes in milliseconds, and a real holder is still
refused, a quarter of a second later; the workspace write lock already waits
5 s. `forget`'s probe of every lease file goes through the same function, since
it is the same kind of lock. Two tests: one with a thread spawning processes
takes and drops the lease 400 times without a refusal, and with the window set
to zero it failed in rounds 1 to 3 on each of three runs; the other shows that a
real holder is still refused after the window.

The row in `.continue/README.md` keeps tracking the intermittent for a week of
macOS CI, and the Linux occurrences from before 1.7.10, which were counted by a
string that four places emitted, stay open on it.

## 1.8.62 - the updater feeds and the queue index are re-measured at 1.8.58

Measured from outside on 24/09, after the owner ran `tools/build-linux.sh
--publish` that afternoon: both Linux feeds moved from `1.8.21` to `1.8.58`,
with 416- and 424-byte signatures, and `/p/tura-notes` lists up to `1.8.58`. The
macOS feed is still `1.7.21`, and the two other Darwin names still answer 404.
`docs/updater.md` now carries that measurement in place of the one from 23/09,
which named `1.8.21` twice, and says in one paragraph what the owner asked on
24/09: an installed `1.6.100` finds the newest version by itself and installs
it only when asked, by ADR-074, and nothing since `1.6.100` changed that.

Touching the queue index means restamping it, and the restamp certifies every
row, so two rows that had gone stale were rewritten, in English, as they were
touched. The updater row now names the feeds as measured today, plus the two
questions of R8-02 and R8-03. The 0.4 row still gave the firmware bit that
blocks KVM on this machine as the reason nothing mobile has been seen running,
and still named "Samir (UEFI)" as who unblocks it. Since ADR-092 the path is the
MacBook and a physical Android, and the row points to OWNER-ACTS §4.

## 1.8.62 - the lease report matches holders by inode and counts the live ones

The instrument from 1.8.43 fired twice in a row on the macOS CI of 1.8.60, a
commit that touched no Rust (`git diff --stat 298fd8c fabd02a`, which is what
justified the one rerun). Run 36040110533:
`receiver_recapture_preserves_old_bytes_before_choice_and_after_publication`
(`recovery.rs:1341`) and then
`saved_receiver_edits_publish_without_a_remote_conflict_or_source_rewrite`
(`recovery.rs:2090`). Both were refused the shared activity lease, and both
reports said the process held zero leases on that file, "so the holder is
outside this process".

Before acting on that answer, the two ways it could have been wrong are closed.
First, the registry matched a holder only by how its path was spelled. On macOS
`/var` is `/private/var`, so a lease taken through the other spelling of the
same file would have been reported as missing. Holders are now matched by path
and by device and inode, and a new test takes a lease through a symlinked
directory and checks that the report finds it. Second, a registry whose mutex
had been poisoned by a panic elsewhere read as an empty list. It is now read
through the poisoning, and the report counts every live lease in the process, so
"none" can no longer be confused with "the registry recorded nothing".

Debug builds only, as before; release builds record nothing. What the answer
turned out to mean is the next commit.

## 1.8.61 - the nine Dependabot pull requests closed themselves as their bumps reached master

R8-00 leaves the queue. The owner's request of 24/09 was to land the open
Dependabot pull requests in master or delete what master already had. #19 was
already there and was closed by hand. The other nine were applied as 1.8.50 to
1.8.58, one push at a time, each only after the previous one was green on all
four operating systems.

What was measured along the way: none of the nine needed closing by hand.
Dependabot closed each one itself ("is up-to-date now, so this is no longer
needed") between 16:51 and 18:02 UTC, as each bump reached master, and deleted
the branch with it. After a `git fetch -p`, the remote lists `master` and nothing
else, and there are no open pull requests. The queue line records that, so the
next round of bumps can skip the closing step.

## 1.8.60 - round 8 enters the queue with one buildable item and four that wait

Round 8 is the answer to the owner's question of 24/09 — what is left to
produce — measured instead of guessed. The queue had nothing open and nine
parked items. The only milestone with work left is 0.4, and nearly every line of
`ACCEPTANCE-0.4.md` needs a device.

Five items. R8-00 is the owner's other request that day: ten open Dependabot
pull requests. #19 was already in master and was closed; the other nine were
applied by hand as 1.8.50 to 1.8.58. Measured since: Dependabot closes a pull
request and deletes its branch by itself once the bump is in master (#23
disappeared minutes after 1.8.50), so what is left of the item is checking the
remote at the end.

R8-01, polling with a budget (`MOBILE-0.4.md` §Polling), was the one 0.4 line
that looked buildable without a device. It is parked, and the reason is written
into the line: the budget belongs to the adapter surface, changing that surface
is a Y bump, and the only adapter that would declare anything other than
today's 5 s is SAF, which does not exist yet. Built now, it would be a mechanism
with one constant producer.

R8-02 (install updates without asking) would reverse part of ADR-074, and R8-03
(the Linux feed following master) is a publication the loop's scope does not
cover. Both are questions on the board. The owner ran the Linux publish at 13:43
the same day, and the feed moved from 1.8.21 to 1.8.58, measured from outside —
which retires the 1.8.21 built from a dirty tree, but not the question of who
publishes the next one. R8-04 waits for ten green nights on the
Windows crash leg; the first came on 24/09.

## 1.8.60 - the loop's state files record that round 7 ended with its scope exhausted

The loop harness's own records — `STATE.json`, `STATUS.md`, `INDEX.md` and
entries 0030 to 0033 — now say how round 7 closed on 23/09 at 19:41: stopped by
scope exhaustion after four iterations, with 126 queue items done through 1.8.44
and what remained (R7-04, R7-08, R7-09, the 1.8.0 signature, the acceptance
walks, the macOS feed) waiting on the owner, a device or the MacBook. The
verdict quoted in `STATUS.md` lists what each hypothesis measured, so the next
round starts from the sweep rather than repeating it.

Entries 0030 and 0031 are the harness recording the same R7-10 turn twice. They
stay as written: the log is the harness's, and correcting it by hand would make
it a record of the correction instead.

## 1.8.59 - the repository stops choosing the model

`CLAUDE_CODE_SUBAGENT_MODEL` leaves `.claude/settings.json`. The model is now the user's
choice, made with `/model`, and a subagent inherits it: by default Claude Code gives a
subagent the session's model, and this variable was the only thing making it different —
with the session on Opus 5.5, subagents were measured on Opus 5, because the variable names
the `opus` alias and the alias still resolves through the organization's managed pin.

`.claude/README.md`, `README.md` stop(s) describing a model profile.

Rule and measurement: repodocs ADR-027.

No test: configuration and documents. Checked that the file parses and that repodocs
runbook §7's check is silent here.

## 1.8.58 - the Caddy image digest in the compose deployment

Dependabot #26. The tag does not move — it is `2-alpine` before and after — and
the digest does, which is the whole point of pinning by digest: the same tag
served different bytes, and this records which bytes this deployment runs. The
image is the TLS front of the two-line `compose.yml` deployment, not of the
`cotenant` templates, which use the host's nginx or Apache.

The digest is the one Dependabot resolved (#26), not one derived here; nothing
else in the repository carried the old one.

## 1.8.57 - jsdom 30.0.1 to 30.1.0

Dependabot #21. The DOM the component tests run against, a development
dependency: it ships in nothing, which is why `THIRD-PARTY-NOTICES.md` does not
move — that file lists the production closure, and this is the check that it
does. The 30 test files and 189 tests pass on it, which is the whole of what
this dependency does here.

## 1.8.56 - lucide-react 1.45.0 to 1.47.0

Dependabot #28, the same package `1.6.54` last moved by hand for the same
reason. Two minor releases of the icon set; every icon this application uses is
imported by name, so a removed one would fail the type check rather than render
blank. It does not: the 189 frontend tests and `tsc` pass. The contrast gate
also passes, which is what says the icons still read against every surface.

## 1.8.55 - @codemirror/view 6.43.11 to 6.43.12

Dependabot #22. The editor's view layer — the DOM the user types into, and the
one CodeMirror package whose behaviour the tests here cannot fully reach, since
`Editor.tsx`'s dispatch is what a device exercises. A patch release; the range
follows, `^6.36.0` to `^6.43.12`. The 189 frontend tests and the type check
pass, and `'unsafe-inline'` for styles stays the CodeMirror requirement
`ARCHITECTURE.md` §10 already records.

## 1.8.54 - @codemirror/commands 6.11.0 to 6.11.1

Dependabot #24. The editor's command set — the keymap behind undo, indent and
the Markdown toolbar's six marks. A patch release; the declared range follows
the installed version, `^6.7.1` to `^6.11.1`. The 189 frontend tests and the
type check pass.

## 1.8.53 - @codemirror/state 6.7.4 to 6.7.5

Dependabot #25. The editor's document and selection model, a patch release. The
declared range moves with it — `^6.5.0` to `^6.7.5` — because a range that
still permits the version before the one we install says nothing true about
what was tested. The 189 frontend tests and the type check pass.

## 1.8.52 - trash 5.2.8 to 5.2.9

Dependabot #27. A patch release of the crate that implements the Freedesktop
bin, the Recycle Bin and the Finder trash. It is a desktop-only dependency by
construction (`Caps::LOCAL.trash` is `false` on iOS and Android, and the crate
is not compiled there at all, ADR-040), so this moves nothing on mobile. The
`notes-fs` suite passes, including the delete tests that assert an undoable
delete reports `DeleteOutcome::Trashed` and a permanent one says so.

## 1.8.51 - pdf-extract 0.12.0 to 0.12.1

Dependabot #29. A patch release of the crate behind `pdf_extract`, the command
that reads a dropped PDF's text; no other crate moves with it. The two tests
that cover it pass, including the one for the standard-encoding file that
`1.4.x` added after a PDF came back as mojibake.

## 1.8.50 - the HTML sanitizer moves to ammonia 4.2.0, parser and all

Dependabot #23. The HTML sanitizer the preview depends on for everything it
refuses, so this bump is read rather than waved through: 4.2.0 carries
`html5ever` 0.39 → 0.40.1 and `markup5ever` with it, moves `cssparser` 0.37 →
0.38 (still MPL-2.0, still named in `THIRD-PARTY-NOTICES.md`), and adds the
`phf`, `string_cache` and `web_atoms` crates its new atom tables use. Nothing
was dropped.

The evidence is the corpus that exists for this: every file in `fixtures/xss/`
still produces no `<script>`, no `javascript:` link, no `file:` image, no
`data:` outside the raster allowlist, and no remote fetch without the opt-in —
25 tests, plus the 50 of the renderer and the goldens. `THIRD-PARTY-NOTICES.md`
is regenerated, and the licence check passes with the four new crates on the
allowlist.

## 1.8.49 - the model pin leaves .claude/settings.json

`"model": "opus[1m]"` and the `ANTHROPIC_DEFAULT_OPUS_MODEL` env pin are gone.
The window suffix was a version pin in disguise — the 1M variant existed only for the
previous Opus, so every session was born on it while the catalog already offered the
newer one. The env var is worse than a pin: it redefines what `opus` means for
everything that reads it, the model picker included.

It unblocks nothing on its own: the deciding layer is the account's server-managed
settings, which outrank every local file. Rule, measurement and what to write instead
(`"model": "opus55"`, the version named): repodocs ADR-026.

No test: two JSON keys and a comment. Checked that the file still parses.

## 1.8.48 - six duplicate queue lines harvested from the chat leave the execution queue

The loop archives the last message of each turn and harvested the list of
pending items out of it, which put six `- [ ]` lines into `.loop/QUEUE.md` with
the markdown half-eaten (`R7-04:**`). None of them is new work: three repeat
this round's own `🔒` items and three are owner acts already on the board (the
server signing, the acceptance walks, the macOS feed). Left as they were, every
future stop would pick one up as the next thing to build.

They are marked `🔒` with a note saying where they came from, so the record
stays and the execution queue is empty. Round 7 ends with 0 open items and 9
parked, all of them waiting on the owner, a device or the MacBook.

## 1.8.47 - a refused sync application in the tests says what it actually returned

The macOS CI of 1.8.37 failed on
`collision_never_creates_intent_and_future_application_state_is_preserved`, at
`assert!(matches!(receiver.apply(&data), Err(Error::ApplicationBlocked { .. })))`.
That assertion discards the value, so the log says only that the pattern did
not match: whether the collision went undetected and the call returned `Ok` --
which would mean a received note overwriting a file the queue does not know --
or whether some other refusal came back, cannot be told apart. 1.8.37 changed
only `notes-markdown` and its fixtures, so the code this test exercises did not
move.

**The five `ApplicationBlocked` assertions in `recovery.rs` are now
`blocked(...)`**, which panics with the value it received. A test proves the
diagnostic itself: it catches the panic for `Ok(7)` and for `Error::Conflict`
and checks each is named. This is not a fix for the failure; it is what makes
the next one legible, the same reason 1.6.10 made `ApplicationBlocked` carry its
cause and 1.8.43 made a refused lease name its holder.

Worth recording: a lease timeout maps to `ApplicationBlocked` and would have
made this assertion **pass**, so this red is not the intermittent the other
macOS failures are.

## 1.8.46 - the Windows crash loop ends the writer with taskkill, and does not block while that is proven

The Windows leg of the crash loop, added in 1.8.24, died silently in both runs
on 1.8.25 (once around round 120, once around round 550) with exit code 2304,
`9 << 8`: the shell itself received SIGKILL. The loop, the writer and the
workflow were identical to 1.8.24, where the leg passed. The only thing in the
loop that sends SIGKILL is `kill -9`, and under Git Bash a signal to a native
Windows process goes through MSYS's own process table.

**On Windows the writer is now ended with `taskkill //F` on its Windows pid**
(`/proc/<pid>/winpid`, read as it starts), which never touches MSYS's table.
The per-round trace of 1.8.45 stays, so if the shell still dies, the log shows
the round and the pids. **The Windows leg is `continue-on-error` while that is
proven**: it still runs and reports on every push and every night, and the
workflow does not fail on it. The comment in `crash.yml` says when to remove
that: ten nightly runs in a row without failing. Linux, macOS and Arch are
unchanged and still block.

## 1.8.45 - the Windows crash loop logs every round, so a silent death shows where it happened

The crash loop's new Windows job (1.8.24) passed once and then, on 1.8.25, died
between rounds 100 and 200 with exit code 2304, which is `9 << 8`: the shell
itself was killed. It printed no `FAIL` line, so nothing said which round, which
process, or what the kill hit. The loop, the writer and the workflow were
byte-identical between the two runs; 1.8.25 touched only the updater.

**On Windows each round is now traced to stderr**: the MSYS pid the loop holds,
the Windows pid behind it (`/proc/<pid>/winpid`), and the status `wait`
returned. The next such death leaves its last round in the job log. The suspect
to check, not a conclusion, is Git Bash's `kill -9` reaching a process other
than the writer. Linux and macOS print nothing new, and the stub self-test and a
local 20-round run still pass.

## 1.8.44 - the 0.6 queue document stops listing retention as unbuilt

`.continue/0.6-sync.md` still named R7-05 (higher limits and the warning before
the 507) among the work that did not exist yet, one version after 1.8.42 built
it. That is the failure golden rule 4 describes: a document made stale by a
change. It now records R7-05 as built and specified in `SYNC-0.6.md`, R7-04 as
waiting on the owner's answer to ADR-096, and R7-08 as parked until the MacBook
has an environment. The item stays in the queue until all three exist.

## 1.8.43 - a refused activity lease names who holds it, in every test build

The recovery-test intermittent came back in 1.8.5's and 1.8.15's CI on macOS.
The second time the message was `activity state file (exclusive)`. Since 1.8.12
that can only be `WouldBlock`, so something really held the lease at that
moment, inside the test's own data directory. Reading the code finds no holder:
no nested workspace service, no thread keeping the lease, nothing in the binary
that forks.

**So the next occurrence will name it.** `activity::acquire` now returns a
`Lease`. In debug builds (every test) each live lease records the stack that
took it, and a refusal prints the in-process holders of that lock file to
stderr, which `cargo test` shows for a failing test. If the list is empty, the
holder is outside the process. Release builds record nothing. A unit test checks
that a held exclusive lease is named and that dropping it clears it.

This instruments the problem and does not claim to fix it. The row tracking the
intermittent in `.continue/README.md` says so.

## 1.8.42 - the sync inbox holds twice as much, and the app warns from 80% instead of learning at the 507

Owner answer `q_retencao` (ADR-087): nothing is ever purged automatically, the
limits go up with their reason written beside them, and the client warns before
the ceiling, so nobody learns about it from a `507`.

**Measured before choosing.** The vault is one document, and every page and
every fetch loads, parses and revalidates all of it, so a request costs in
proportion to the vault. At the old ceiling (30 MiB of content, a 42 MB vault on
disk) that was about 99 ms per page or fetch in a release build; the ignored
test `vault_cost_at_the_capacity_ceiling` reproduces it. **The limits double**
to 64 MiB of decoded content, 128 MiB of serialized state and 20,000 revisions,
on the server and in the client queue that has to hold the same history. At the
new ceiling a pass of twenty fetches costs about four seconds of server time,
and the eight request slots can hold about two gigabytes of parsed vault, which
is what a small VPS carries. A bigger ceiling needs a vault that is not one
document, and `sync.rs` says so beside the numbers.

**`GET /v1/workspaces/{workspace}/sync/capacity`** (Read permission, in the
OpenAPI contract) answers the content bytes and revisions against their limits.
The desktop client asks once per pass and never fails a pass over it, and a
server older than this answers 404, which means no warning. From 80% of either
limit the device panel says the inbox is filling and that the operator should
prune confirmed history before 100%, where new changes are refused and kept on
the device. `SYNC-0.6.md` specifies all of it, and `CLAUDE.md`, `AGENTS.md` and
the queue index stop saying retention is specified nowhere.

Tests: the endpoint reports zero, then 1000 bytes and one revision, with the new
maxima; `percent()` takes the fuller limit and caps at 100; a controller pass
records nothing from a server that cannot say and 85 from one that can; the
panel warns at 85% and not at 79%.

## 1.8.41 - ADR-096 proposes how a device is revoked from the app, and R7-04 waits on the owner's answer

The owner asked for a screen listing connected devices with revocation one at a
time, "now if it can be done" (answer `q_dispositivo`, ADR-086). ADR-086 bounded
it by `docs/security.md` §4.10: an administrative service binds to loopback or
a private interface, and the sync server is public. It left the choice between
a user-level action and an off-interface admin surface to this item, and said
to ask the owner if neither clearly satisfied §4.10.

Neither does clearly, so **ADR-096 is written as `PROPOSED`, not built**. It
proposes a seventh permission, `devices`, off by default and granted from the
host. It lets a credential list its own workspace's devices and revoke another
device's credential there, audited, and nothing else: no creation, no
un-revoking, no retirement, no other workspace. The cost is stated in the ADR:
a leaked credential holding it can revoke the workspace's other devices,
recoverable from the host with nothing lost. R7-04 is parked with that yes/no
question.

## 1.8.40 - the tab bar implements the tabs pattern it announces

The tab strip declared `role="tablist"` and implemented none of the pattern. Each
`role="tab"` sat inside a plain `<div>`, so no tab belonged to the list and a
screen reader heard a lone "tab, selected" rather than "tab 2 of 4"; every tab
and every close button was its own Tab stop (seven presses to reach the fourth
note); the arrows did nothing; and nothing linked a tab to the panel it shows.

**Now:** the wrappers are `role="presentation"`, and the New-note button moves
out of the list; one tab (the active one) is in the Tab order; Left and Right
wrap, Home and End jump, each opening the tab it lands on; Delete closes the
focused tab; close buttons leave the Tab order and stay one click away; every
tab has `aria-controls="note-panel"`, and the editor area is `role="tabpanel"`.
`Tabs.test.tsx` checks the ownership, the single stop, the keys and the close.

## 1.8.39 - a workspace opened read-only says so, and why

`WorkspaceInfo.read_only` has carried a reason since the `TooNew` case was
handled (`schema_ahead`, with the format found), and a second one since R6-05
(`identity_lost`). No file in `src/` read it. A workspace opened read-only
looked writable until the first save was refused.

**A banner now says so, and why**: state written by a newer version, with the
format, and to open it with that version; or the identity record missing, with
restoring from a backup or forgetting the workspace from the start screen as the
ways out. The two are worded apart because one resolves itself and the other is
damage. `ReadOnlyBanner` is its own component with three tests.

## 1.8.38 - the governance pages name SPIKE-0.0.md as milestone 0.0's acceptance walk

`docs/roadmap.md`, `CLAUDE.md` and `AGENTS.md` said every delivered milestone,
0.0 included, had its own walk in `ACCEPTANCE-*.md`. The 0.0 walk is §2 of
`SPIKE-0.0.md`, named apart on purpose (a spike's product is evidence, not
software), and the glob excludes it. A session looking for milestones without an
acceptance page would find 0.0 missing and create a duplicate, which is what
happened once for 0.7. The link checker cannot see it, because the citation is a
glob in prose.

The exception is now written into the sentence in all three places.
`CLAUDE.md` and `AGENTS.md` remain byte-identical below the H1. "None of them
ticked" was checked and is right for 0.0 too: the three ticked boxes in
`SPIKE-0.0.md` are the ADR-033 dmabuf regression check, not the owner's walk.

## 1.8.37 - link spans inside inline code point at the link, and the golden that had blessed the wrong value is corrected

Links found inside inline code are reported with `in_code: true` so the rename
tool can say what it did not touch, and their spans were wrong. The span of the
whole code span starts at its opening backticks, while the scanner walked the
content with them stripped (and newlines collapsed), so every offset fell short
by the backtick run: `fixtures/markdown/links.doc.json` had blessed `314..327`,
which slices to `` `[x](outra.md ``. A target with a multibyte character could
put a span boundary inside that character. Latent, because every consumer
filters `in_code` out before slicing; the contract crossing the IPC was wrong.

**The scanner now reads the span's own source bytes between its backtick
runs**, which CommonMark makes equal in length, so offsets are source offsets.
The golden was re-blessed by reading the diff: every span was checked by slicing
the source. The corpus gains `` `[e](€.md)` `` in single and double backticks
and a link inside a fenced block, where `code-blocks.doc.json` previously fixed
no in-code span at all.

## 1.8.36 - notes-mcp announces the first version in version.md, not the whole file

`initialize` answered `serverInfo.version` with the whole of `version.md`,
trimmed. Every other reader of that file (`release.sh`, `stamp-version.sh`, the
build scripts, `build.yml`, `deploy-server.sh`, `tauri.mjs`) takes the **first**
`X.Y.Z`, because the versioning norm allows the file to be a Markdown document.
Adopting that form would have made every MCP client show a paragraph where the
version goes.

**`notes_mcp::server_version()` takes the first semver**, like the rest. Tests:
the announced version parses as three numbers, and the extraction picks
`2.10.3` out of a Markdown sentence and skips a date and a two-part number.

## 1.8.35 - creating a note leaves at most one temporary per path, and stale ones are swept

`tmp_path` explains at length why a random temporary name is wrong: every crash
leaves a new one, so they accumulate in the user's folder for good.
`create_new`, ten lines below, used `tempfile` with a random suffix. `Drop`
cleans up, but nothing does after a `SIGKILL` or a power cut, which is the only
case the rule is about. Repeating a create of one path (a sync `apply` rerun
after being killed, the same note name made again) left one more hidden file
each time, invisible from inside Tura.

**The temporary name is now deterministic per target**
(`.notes-create-<name>.tmp`), removed and recreated with `O_EXCL` exactly as
`write_atomic` does, so it cannot be followed as a planted link, and published
with the exclusive rename (a hard link where the volume has none), so a create
still never replaces an existing note. **The path walk that already visits every
directory at open removes `.notes-create-*.tmp` files older than ten minutes**,
which also covers the one-off attachment targets no naming can bound, and the
random leftovers of earlier versions, which share the prefix. `tempfile` moves
to `notes-fs`'s dev-dependencies.

Tests: a leftover from a killed create is taken over and nothing remains after a
successful or a refused create (red on the previous code, which left it); a
planted link at the temporary name is not followed; a stale leftover is swept and
a fresh one is left, and neither is listed.

## 1.8.34 - a path index whose thread could not start stops saying it is still building

`PathIndex::start` spawned the walk with `.spawn(...).ok()`. When the thread
could not be created (thread or memory exhaustion, a tight `RLIMIT_NPROC` in a
container or a mobile shell), the closure that clears `building` was dropped
unrun, so `building` stayed `true` and `paths` empty. `quick_open` replaces an
index only when it is not building, so it never retried: `Ctrl+P` answered
"still building" with nothing in it until the workspace was closed.
`content_index::Job::start` already handled the same case.

**A failed spawn now clears `building`** (`settle_spawn`), so the next
invalidation retries the walk. A unit test drives both outcomes.

## 1.8.33 - the updater's state is re-measured from outside, and the queue index cannot keep an old stamp

Two ACTIVE pages told a new session the desktop updater was blocked when it
was not. `docs/updater.md` and the "Atualização desktop" row of
`.continue/README.md` said the Linux feeds were at `1.6.3`, `/p/tura-notes` still
said *In preparation*, a publish still had to run, and the updater key was
missing (they named the notarisation files, not `~/.config/tura-notes/updater.key`).
`updater.md` also said there was no macOS feed. The index sat under a stamp
saying every row had been checked at `1.6.62`.

**Measured from outside on 23/09:** `linux-x86_64-deb.json` and
`linux-x86_64-appimage.json` at `1.8.21`; `darwin-aarch64-app.json` at `1.7.21`;
`darwin-aarch64.json` and `darwin-x86_64-app.json` answer 404; `/p/tura-notes`
lists releases up to `1.8.21`. What remains is the acceptance, an installed
upgrade on each format and the ADR-082 `.deb` takeover. The new fact is that
the feeds are not in step: macOS clients are offered `1.7.21` while Linux
clients get `1.8.21`, because each platform publishes from its own build run.
The 18/09 measurement stays below as a dated record.

**`tools/queue-stamp.sh`, in the gate and CI, fails when `.continue/README.md`
changes and its status line still names an older version**, so the stamp can no
longer certify rows it did not see. The index is restamped at this version after
reading every row. R7-09 (the Windows-only recovery intermittent) is parked with
a question for the owner: the diagnosis needs one Windows run, and the only
in-scope route would be a side branch or PR, which the loop's scope does not
cover.

## 1.8.32 - every package carries the licenses of what it links, and the gate refuses a license it does not allow

Every package said *MIT © Samir Hanna Verza* and nothing else, while the
binaries statically link hundreds of crates (six under MPL-2.0: `cssparser`,
`cssparser-macros`, `dtoa-short`, `option-ext`, `selectors`, arriving through
the ammonia/servo stack that sanitises the preview) and the app ships a bundle of
npm packages. `NOTICE` said "None yet." above an example copied from another
project, and nothing in the repository checked licensing at all.

**`THIRD-PARTY-NOTICES.md` is generated by `tools/third-party.py` and
committed.** It walks the normal (not build, not dev) dependencies of the four
shipped binaries from `cargo metadata`, plus the production npm closure; lists
every package with version, license and source; names the MPL-2.0 components and
where their unmodified source is; and carries each license text once. **The
`.deb` and AppImage install it under `/usr/share/doc/tura-notes/`**, the server
and CLI tarballs and the app tarball carry it beside `LICENSE`, and the AUR
package installs it under `/usr/share/licenses/` and declares the licenses it
bundles. `NOTICE` points to it.

**The gate and CI run `tools/third-party.py --check`**: it fails when the file
is stale, and when any dependency's license is not on an allowlist of permissive
and weak-copyleft licenses, so a GPL dependency cannot arrive unnoticed. The CI
contracts job has no `node_modules`, so there it compares the Rust rows exactly
and says so.

## 1.8.31 - third-party actions are pinned to commits in the jobs that build and publish what gets signed

`build.yml` ran `dtolnay/rust-toolchain@stable` (a branch) and
`Swatinem/rust-cache@v2` (a movable tag) inside jobs that hold
`contents: write`, compile what is published, and write the `.sha256` that
`tools/sign-server-release.sh` checks before the offline key signs the bytes.
Whoever can move either ref runs code there, and the signature would then vouch
for their build. ADR-081 accepts "the CI is trusted"; it did not mean a third
party's branch.

**Both are pinned to commits** (`6bed076…` for `stable`, `6323deb…` for
`v2.9.2`, which is what `v2` pointed at). Dependabot already watches
`github-actions` and proposes a new SHA as it would a tag.
`tools/action-pins.py`, in the gate and CI, fails when a workflow that grants
`contents: write` uses a non-GitHub action by anything but a 40-character SHA; it
flags all four uses on the previous `build.yml`. The Arch job's `archlinux:latest`
image is the named residual: it changes daily, Dependabot does not track
workflow container images, and a digest pin would rot into a stale toolchain.

## 1.8.30 - a minor release no longer loses its artifacts because the Release workflow ended badly

`build.yml` is the only producer of the `.deb`, the AppImage and the server and
CLI tarballs, and it ran on `workflow_run: [Release]`. Its first step stopped on
any conclusion other than success -- a transient `gh` error, a cancelled run, two
runs racing to create one Release -- before the checks that would have decided
correctly. Artifacts are built only for `X.Y.0`, and nothing re-triggers without
a new number, so that minor kept notes and zero assets permanently, and
`deploy-server.sh` would then 404 on it. A third path lost it with the Release
workflow green: `release.sh` stopping for a low API budget returned 9, and
`--current` dropped it and exited 0.

**`build.yml` now decides from the Release itself**: does it exist, and does it
already carry the `.SRCINFO` sentinel? The conclusion becomes a notice.
**`release.sh` counts a create that failed because the Release now exists as
skipped** (another run made it), and **carries the stop status to its exit**.

`tools/tests/test_release_exit.py` (gate and CI) runs the script against a fake
`gh`: the race is a success, the low-budget stop and a create that left nothing
are failures. The first two fail on the previous script.

## 1.8.29 - the no-fs-capability check refuses to pass when its directory is missing, and reads inline capabilities

The step whose whole job is to prove a negative -- no `fs:*` permission reaches
the webview -- failed open. The gate ran `! grep -rqE … capabilities/`, and
grep's status 2 for a missing directory became a pass; the CI copy had the same
hole in `if` form and printed "no fs capability granted". A Tauri upgrade or a
reorganisation that moved the directory would have let `fs:allow-read-file`
ship with both green. Reproduced: moving the directory aside passed both.

**One script, `tools/no-fs-capability.sh`, now serves the gate and CI**, so the
two copies cannot drift again. It refuses to pass unless the capabilities
directory exists and holds at least one capability file, and it also reads
`tauri*.conf.json`, because Tauri 2 accepts capabilities inline under
`app.security.capabilities` without any directory change. Checked by breaking it
on purpose: a moved directory and an inline `fs:allow-read-file` both fail;
restored, it passes.

## 1.8.28 - the webview loses the unused clipboard read grant, and the capability file stops claiming a jail it does not have

Two defects in the file an auditor opens first.

**The webview could read the OS clipboard without a gesture or a prompt**, and
nothing used it. `capabilities/default.json` granted
`clipboard-manager:allow-read-text` and `allow-write-text`, `lib.rs` initialised
the plugin, and not one line of the front end called it (the JS package was not
even installed); every clipboard operation used the web platform. The read grant
was the only permission in the file that reaches data outside the application:
a password, a TOTP, the `nt_…` bearer the owner copies into a token file. The
plugin, its initialisation, its dependency and both grants are removed; the
lockfile loses 28 packages it pulled in.

**The file described a jail that does not exist.** It said the dialog was
"directories only" and that every read goes through a command validating the
path against the workspace root. `dialog:allow-open` has no such scope, a file
choice cannot be scoped, and two commands read outside the root. The description
and `ARCHITECTURE.md` §12 now name them with their guards, which are what an
auditor should check: `pdf_extract` reads any regular file up to 32 MiB that
parses as a PDF and returns only its text; `sync_control_probe`'s `token_file`
must be a `0600` file holding one `nt_` bearer of at most 199 characters, sent
only to the origin being probed.
## 1.8.28 - three tests stop assuming the asset URL is spelled the same on every platform

1.8.27 made the renderer emit each platform's own asset origin:
`http://notes-asset.localhost/` on Windows and Android, `notes-asset://`
elsewhere. Its CI then failed on `rust (windows-latest)`, because
`notes-core/tests/preview.rs` looked for the literal `notes-asset://`. Two more
tests would have failed after it (cargo stops at the first failing binary): the
xss corpus and the markdown goldens.

**The core preview test now builds its expectation from `ASSET_ORIGIN`**, and the
xss and golden tests normalise this platform's origin back to `notes-asset://`
before they compare. The goldens keep one spelling, and every rule they check
means the same thing everywhere. Checked here by forcing the Windows origin and
running every `notes-markdown` and `notes-core` test binary: the only failure
was the test that asserts which origin the real platform uses, as it should be.

## 1.8.27 - images load on Windows and Android, where the webview serves notes-asset over http

On Windows and Android every image in every note was a broken icon, with no
error on the Rust side. WebView2 and the Android WebView do not route a custom
scheme as itself; Tauri serves it there as `http://notes-asset.localhost/`. The
handler in `asset.rs` already accepted that form. The renderer still emitted
`notes-asset://…`, and the CSP allowed only `notes-asset:`, so no URL could both
reach the handler and pass the CSP. Latent until now: the Windows installer job
is off and the 0.4 Android build has never run.

**`notes_markdown::ASSET_ORIGIN` is the platform's form, chosen at compile
time**, and the renderer emits it. The sanitizer keeps an `http:` asset URL only
where that is the platform's spelling; on Linux and macOS the same host is a real
request to this machine's port 80, so it stays remote and obeys the opt-in.
`tauri.windows.conf.json` and `tauri.android.conf.json` add exactly
`http://notes-asset.localhost` to `img-src`, and `tools/csp.py` fails if they add
anything else. `ACCEPTANCE-0.1b` had said this URL shape was "asserted by
reading"; it now says the reading was wrong and that neither platform has run it.

## 1.8.26 - reqwest 0.13.4 to 0.13.5, with the Windows clippy step back in the gate

The bump was tried and reverted earlier because the gate could not run its
`clippy (windows)` step without a MinGW C compiler, and this round's rule is that
the `NOTES_NO_WINDOWS_CHECK` escape hatch never covers a commit that touches
Rust. MinGW is installed now, and the whole gate ran.

`reqwest` stays pinned exactly (ADR-046), now at `=0.13.5`. The first attempt
seemed to drag `windows-core` 0.61 → 0.62, `base64` 0.22 → 0.23 and `getrandom`
0.3 → 0.4 along; measured again, those versions were already in the lockfile
for other crates, and `reqwest` 0.13.5 simply uses them. No crate enters or
leaves the tree. `SYNC-0.6.md` names the new version. Dependabot's PR #19 closes
by itself when `master` carries it.

## 1.8.25 - the updater tells a Mac copy running from the disk image or a translocated download to move to Applications

On macOS the updater offered an update it could not install whenever the app
ran from the mounted `.dmg` (`/Volumes/…`) or from the read-only copy
Gatekeeper's App Translocation makes of a quarantined download. Renaming the new
`.app` into place crosses devices from there and fails with `EXDEV` without ever
asking for a password. `docs/updater.md` diagnosed it by hand; 1.6.69 made the
failure name its cause. The app still made the offer first.

**`supported()` now refuses there, and says why.** `misplaced_path` recognises
both locations from `current_exe()`; `UpdateStatus` gains `relocate`, and the
interface shows *"running from the disk image or a temporary copy macOS made …
drag it into Applications"*, even on the automatic check, since it is the one
unsupported case the user can fix. Other platforms are unaffected.

Tests: `misplaced_path` on disk-image, translocated, `/Applications`,
`~/Applications` and Linux paths; the store moves to `relocate` with and without
being asked, and an unsupported package still stays quiet unless asked. The
queue-index row for this item leaves `.continue/`.

## 1.8.24 - the crash-save loop runs on macOS, Windows and Arch, and every night

Owner answer `q_crashloop`: the CI meets the document, not the other way
round. `ARCHITECTURE.md` §14 said the crash loop ran "on all four CI OS, nightly
and on release"; it ran on `ubuntu-latest`, on push, and nowhere else. The
Windows replacement path (`ReplaceFileW`) and macOS had no crash coverage on any
machine.

**The loop now lives in `.github/workflows/crash.yml`**, a reusable workflow that
`ci.yml` calls on every push to `master` (and on a pull request labelled
`run-crash-loop`) and that also runs by itself at 03:41 UTC every night, without
the rest of CI. It runs on `ubuntu-latest`, `macos-latest`, `windows-latest` and
an `archlinux:latest` container. On Windows the script finds `crash-writer.exe`,
and because Git Bash terminates a native process rather than signalling it, a
round there must merely not end with the writer's own statuses (0, 2, 101)
instead of exactly 137.

The same §14 row said the writer ran against `fixtures/large`; it runs against a
fresh `mktemp -d`. And `fixtures/large` is generated by hand with
`tools/gen-large.sh`, not in CI as the page said; the two timed measurements that
read it stay the owner's to run.

## 1.8.23 - the crash-save loop fails when its writer never wrote

The flagship 0.1a check -- a thousand kills mid-save never leave a truncated
note -- could pass without one atomic write happening. `crash-save-loop.sh`
started the writer, killed it, and ran `wait` with the status thrown away; the
check then validated whatever was on disk against its own header, and the seed
the loop writes first (`LEN=1`) is a valid payload. A writer that exited by
itself -- `write_atomic` failing on a full or read-only TMPDIR (exit 2), a panic
(101), a stale binary -- left the seed in place, and every round was green.
Reproduced with a stub that exits 101: 5/5 green.

**Every round must now end by the `SIGKILL` the loop sent (status 137), and at
least one round must find something other than the seed on disk** (the writer's
first payload is `LEN=100`). `CRASH_WRITER` lets another binary stand in, and
`tools/tests/test_crash_loop.py`, in the gate and the CI contracts job, runs
three stubs: one that exits 101 and one that never writes both fail the run with
the reason named, and one that writes and is killed passes. The real loop, 60
rounds locally, still passes.

## 1.8.22 - the Welcome screen can forget a workspace or remove all of Tura's data

ADR-091 (owner answer `q_dados`): what Tura keeps about the user's notes can be
removed from inside the app, without reading documentation to find the
directory. That covers the full text of every opened note in the search index,
drafts, conflict copies, and the list of every folder ever opened. Uninstalling
left all of it, and nothing in the app, the packages or the documentation named
it.

**Two actions on the Welcome screen, each behind a confirmation.** *Forget*, on
each recent workspace, removes that workspace's `workspaces/<id>/` and its
enrollment entry; the folder and its notes are not touched. *Remove Tura's
data…* removes every workspace's state, the enrollment, the settings and the
device-sync configuration, then restarts into a first run. It restarts rather
than resets because the sync controller and the window hold configuration in
memory, and a fresh process is the one state nothing can have left behind.

**Both refuse, and say why, where the action was taken.** They refuse while any
draft exists, with the new `CoreError::DraftsPending { count }`. A draft is the
only copy of what was typed into it, so it is resolved in the app and never
deleted as a side effect of tidying. An unreadable draft counts too. They also
refuse while another process (a second window, `notes-mcp`) holds the
workspace's activity lease, which they take exclusively, and while the
workspace is open here. **Only names this application writes are removed**,
because `NOTES_DATA_DIR` can point anywhere, and the directory itself goes only
if nothing else is left in it. A device-sync queue folder the user chose is
theirs and stays.

Tests: `tests/forget.rs` covers forgetting one workspace while the other and
the notes remain, refusal with one draft (the draft is still there afterwards),
refusal while the workspace is open here and while a second service holds it,
and removing everything while leaving an unknown file (then the empty
directory goes). Two Welcome tests check that nothing is forgotten before the
confirmation and that a `drafts_pending` refusal shows its count.

## 1.8.21 - the application's data directory is readable by its user and nobody else

`~/.local/share/notes/` holds the full text of every note ever opened (the
content index), drafts that by design never expire, conflict snapshots and the
identity registry. It was created `0755`, and its files `0644`, so every
account on the machine could read all of it. On the machine the finding came
from, `index.db` alone was 108 MB of note text with those permissions.

**On Unix the data directory is now `0700`, set on every start**, which also
closes existing installs: nothing below a directory other accounts cannot enter
is reachable by them. What is created inside is `0600`: state written through
`state::write_atomic` (drafts, sessions, settings), the SQLite databases (the
file is created `0600` before SQLite opens it, and SQLite gives its `-wal` and
`-shm` files the database's mode) and the lock files. No call site changed.
Windows keeps the per-user ACL `%APPDATA%` already has.

`tests/private_store.rs` opens a workspace, builds the content index, closes,
and walks the directory, failing on any file another account could read. Its
first run found two that the plan had missed, `workspaces.lock` and
`index.lock`, both `0664`. A second test checks that an existing `0755`
directory comes back `0700`.

How the user removes this data from inside the app is R6-27 (ADR-091), still
queued.

## 1.8.20 - notes past the first 200 can be listed through MCP

`AgentService` honoured `offset` for `notes_list` and `notes_search`, up to
1,000,000, and the REST API exposes the same thing as `cursor`. The MCP schema
published only `limit`, capped at 200, and `handle` refuses any argument the
schema does not list. So an agent that got 200 paths and `truncated: true`, and
asked for the next page, got `-32602 Invalid tool arguments`. Over stdio MCP
(milestone 0.3, no server) there was no other route: in a 350-note workspace,
150 notes could only be reached by guessing a search that matched them.

**`offset` is published for both tools, and a truncated answer carries
`next_offset`**, so the continuation `truncated` promised can be asked for.
`path` was not added to `notes_list`: the core does not narrow a listing to a
subtree, and publishing an argument that does nothing would be the same empty
promise again.

Test (stdio): 350 notes, pages of 200, all 350 reached by following
`next_offset`, with no `next_offset` on the last page.

## 1.8.19 - the MCP schema declares base_rev's mtime_ns as the string it is on the wire

`BaseRev.mtime_ns` is an `i128` sent as a decimal string on purpose: it is
about 1.7e18, and a JSON number past 9.0e15 is rounded by any JavaScript host
(DECISIONS-0.1a D-16). The REST API never shows the shape, since `base_rev`
travels there as an ETag. `notes_mcp::tools` is the one catalogue that stdio
and `POST /v1/mcp` share, so its schema was the only published declaration of
the type. It said `{"type":"number"}`.

Both ways of reading that were a loss. An agent that obeyed it sent a number,
its host rounded it, the server accepted the rounded value, and every write was
then refused as stale, on every retry. An agent that copied the string, as
KNOWLEDGE-0.3 says to, was refused by any host that validates arguments against
the schema before the call leaves. No test caught it, because the stdio and
`mcp.py` tests echo the parsed object back and so keep the string.

**The schema now says `{"type":"string","pattern":"^-?[0-9]+$"}`**, and the four
write tools' descriptions say to pass `base_rev` exactly as `notes_read`
returned it. That instruction used to exist only on a page no MCP client reads.
The server still accepts a number.

Test (stdio): the published type is `string`, the `base_rev` a read returns is a
string matching the published pattern, and a write sent with it succeeds.

## 1.8.18 - an MCP tool failure no longer hands the agent the server's absolute paths

A failed MCP tool call serialised the whole `CoreError` into the text the agent
receives. The REST API has always reduced the same error to a status and one of
a few constant codes, so the two envelopes of one catalogue disagreed exactly
where server detail lives. The most reachable case needs nothing unusual: a
subdirectory inside the credential's own scope loses its read permission, and
the agent gets
`{"code":"io","op":"read_dir","path":"/srv/notes/workspaces/…","kind":"permission_denied"}`.
The absolute path then sits in the agent's transcript and with whoever hosts
it. REST answered `500 operation_failed` for the same thing. `docs/security.md`
§8 says an error carries no path.

**The failure text is now `{"code": …}` plus only what the agent can act on:**
`disk_rev` on a conflict, which is how it retries; a `path` only when it parses
as workspace-relative, meaning the one the agent sent; the I/O `kind`; a
read-only `reason`; and `"reason": "permission_denied"` when a scope was the
cause. Roots, operation names, messages and absolute paths stay on the server.
`notes-model` moved from a dev-dependency of `notes-mcp` to a normal one.

Tests: the finding's `read_dir` case comes out as
`{"code":"io","kind":"permission_denied"}`. Seven variants with an absolute path
in every string field leave no string starting with `/` and none naming
`/srv`. A relative `not_found` keeps its path, and the permission reason
survives. `KNOWLEDGE-0.3.md` describes the shape.

## 1.8.17 - the server audit names the client behind the proxy and what each MCP call did

Two gaps in one record left an incident uninvestigable. Every API line's `peer`
was the connection's address, which in any proxied deployment (the only
non-loopback one supported) is the proxy, `127.0.0.1` on every line. The real
client address was computed one line earlier to charge the rate limit and then
thrown away. And the record was built from the HTTP verb and route before
dispatch, so every MCP call, including `notes_read`, `notes_delete`,
`tools/list` and a body that did not parse, was `create_or_move` on the hash of
`/v1/mcp`. Forty deletions through a leaked credential read exactly like forty
creations, from the proxy.

**Each line now carries `client`, the charged address, beside `peer`**, so a
forged `X-Forwarded-For` shows up next to the truth instead of replacing it.
**An MCP call is recorded as `mcp:<tool>` or `mcp:<method>`**, and the target is
a hash of the tool's `path` argument, so calls on one note correlate without the
note being named. Nothing the client sent reaches the log verbatim. Tool names
are checked against `api::MCP_TOOLS` and methods against a short list, and
anything else is `mcp:unknown`, `mcp:other` or `mcp:unparsed`. A test holds
`MCP_TOOLS` equal to what `notes_mcp::tools` publishes. `audit_target` had
grown to eight arguments and is now `audit_event(&Event)`.

One limit is written down rather than fixed. The outcome of an MCP line is the
transport's, so a tool that refused inside a successful JSON-RPC answer is still
`ok`.

Tests: behind a proxy, a read, a delete, an unknown tool named `rm -rf /` and a
`tools/list` are logged as four different operations. The two calls on one note
share a reference and the call on another does not, neither path nor the forged
tool name appears in the log, and every line names the proxy as `peer` and the
client as `client`.

## 1.8.16 - a flood of addresses no longer locks every other caller out of the server

The rate limiter kept every window in one map, addresses and credentials
together, capped at 4096 live entries. **At the cap it refused every key it
did not already hold.** Its keys are chosen by whoever sends the request,
because an address is charged before authentication. So 4096 requests from
4096 addresses, trivial from one routed IPv6 /64, meant the next minute
answered 429 to every paired device, and to the deploy script's own
`/healthz` check, which then blamed the service. Re-flooding once a minute
kept it that way at about 68 requests a second.

**At the cap the oldest window is now evicted, and a new key is never refused
for want of room.** The ceiling still bounds memory; what changed is the
direction it fails in. Eviction can hand a flooding client a fresh window,
which lets one caller through, where the old behaviour refused everyone.
Addresses and credentials now have separate tables, so addresses cannot crowd
credentials out. At most 1024 credentials exist, so their table never reaches
its cap. **An IPv6 address is charged by its /64**, so a host holding one has a
single budget rather than 2^64 of them. An IPv4-mapped address is charged as
the IPv4 address it is.

Tests: 4096 proxied addresses spend a request each, and the 4097th still gets
200 on `/healthz` and on an authenticated read (429 on the previous code). 120
addresses in one /64 exhaust its budget while the next /64 is untouched (the
previous code answered 200 to the 121st). `SERVER-0.5.md` states the cap, the
eviction and the /64.

## 1.8.15 - a sync refusal in the desktop app says what happened instead of "This storage does not support that"

R6-17 asked for the pairing conflict to stop reading as *"This storage does not
support that."* The cause turned out to be wider than the conflict. `sync_error`
in the Tauri commands turned **every** sync-client error into
`CoreError::Unsupported`, and the interface renders that code as one fixed
sentence without reading the message, as it should. A conflict, the server
being unreachable, a credential it denied, a capacity limit, and 1.8.14's
*still receiving* all reached the user as the same claim about storage, and
that claim is false for every one of them.

**`CoreError::Sync { cause, received }` carries the client's refusal as a
typed `SyncCause`**, one per variant of `notes_sync_client::Error`, converted
by a `From` in the client crate. Each cause has its own sentence in English and
Portuguese. `receiving` names how many revisions have arrived. A blocking task
that panicked, which was also reported as *unsupported*, is now `Internal`,
the code for a bug. The two preconditions the app checks itself ("no received
workspace open", a poisoned lock) keep `Unsupported`.

The key checker only resolves literal `t("…")` keys, so a new test holds the
line. It lists every `SyncCause` in a `Record` over the generated union, so a
cause added in Rust fails to compile there until it is listed, and then fails
until both catalogues have its sentence. It also checks that a conflict no
longer renders as the storage sentence.

## 1.8.14 - a pairing preview waits for the whole remote history instead of planning from the first page

Pairing two existing folders in *Reconcile* fetched one page, at most twenty
revisions, and built the plan from what was cached. Remote notes on later pages
did not exist in the plan, so their local twins were listed as uploads instead
of links. When a note's creation was on page one and its update on a later
page, the cached half made a conflict up, and the documented remedy for a
conflict (rename the local file so it uploads as a separate note) would then
create a real duplicate identity. The confirmation digest bound the cursor,
so nothing wrong was ever committed. But the screen the user decided from was
wrong, and the fetch dropped `has_more`, so nothing could tell the view was
partial.

**The queue now records whether the server said there was more**, and a
preview on a cache that is not drained is refused with `still receiving from
the server (N revisions so far)`. The field is written only while true, so a
state from before this version reads as drained. **The desktop preview fetches
the remaining pages itself before planning**, up to fifty per request, since
that is the moment the rest is needed and the user is waiting for it. The CLI
keeps its documented bounded `fetch` steps and now says when one more is needed.

Tests: 45 equal files on both sides. Before any fetch and after one page, the
preview is refused and names 0 and then 20 received; once drained it lists 45
links. The previous code previewed 20 links and 25 uploads at the one-page
point. At the controller level, a preview after `pair`'s single page receives
the rest and lists 45 links.

## 1.8.13 - two devices reading sync revisions at once both get an answer

`GET …/sync/revisions` and `GET …/sync/revisions/{id}` went through the same
transaction as a publication, and that transaction takes the vault's lock
exclusively with a `try_write`, which does not wait. It also held the lock for
the whole load: up to 64 MiB read, parsed and revalidated. Two paired devices
polling in the same window meant one of them got `503 busy` for a read that
changes nothing. Its pass then counted a failure, and the next pass was backed
off towards an hour. The bigger the workspace, the wider the window.

**Reads now take the lock shared, and wait for a writer instead of failing on
one**, the way `admin::lock` already reads the credential store on every
request. Nothing on the read path writes. The one exception is a workspace with
no vault yet: its first read writes `vault.json`, which fixes the workspace's
sync identity, so it still goes through the exclusive path. Writers are
unchanged. They still do not wait, so a publication during a read gets
`503 busy`, as it did during another publication.

Tests: holding a shared lock on `vault.lock` by hand stands in for the other
reader, so this needs no timing. Both GETs answer 200 (the previous code
answered `503 {"error":"busy"}`), and a POST in the same window is still 503.
Another test checks that the first read creates the vault and later reads agree
on its workspace id. `SYNC-0.6.md` describes both lock modes.

## 1.8.12 - the activity lease says whether another holder refused it or the operating system did

The recovery-test intermittent came back in the 1.8.5 CI run on macOS, and for
the first time with the cause 1.7.10 made it carry:
`timed out waiting for the activity state file (shared)`. So it was not the
workspace write lock, as the string-matched count had suggested. It was the
activity lease's `try_lock_shared`, which does not wait for anything.

Nothing plausible was holding the lease. The fixture's data directory is its
own, none of the background threads (`notes-index`, `notes-content-index`,
search) captures it, and nothing in the test binary forks. That leaves the
other thing the old `map_err(|_| LockTimeout)` swallowed: an operating-system
error reported as a wait.

**Only `WouldBlock` is a lock wait now.** An interrupted call is retried, as any
interrupted syscall is, and any other error comes back as an I/O error with its
kind. That makes no claim to have fixed the intermittent. It makes the next
occurrence say which of the two it was, and the row that tracks it in
`.continue/README.md` says so.

## 1.8.11 - a sync pass decodes each received payload once, not once per checkpoint

The sync client validates its whole state before every checkpoint, and a pass
writes up to twenty. 1.8.5 made each validation decode every received payload
once instead of twice; it still decoded all of them every time -- base64 both
ways and a BLAKE3 over the bytes -- although a received publication never
changes once accepted. Receiving 45 notes in three pages cost 255 decodes.
It now costs 45.

**`notes_sync::transfer::Measured` remembers a payload check, keyed on the whole
publication rather than its id.** Equal publications carry the same encoded
bytes and the same declared hash, so a check that passed for one passes for the
other; a payload swapped under the same revision id is a different value, misses,
and is decoded and refused. Every structural rule still runs on every call --
only the payload check is remembered. `fetch_into` measures on arrival;
`validate` and `incoming` reuse it.

**The cache lives in the `Store`, one per process, not in the saved state.** The
queue item suggested keeping a verified summary per publication in `client.json`,
but a summary read back from disk would be trusted on load, and the file on disk
is exactly what validation exists to distrust. A new process starts cold and
decodes everything once. The price is a copy of each received publication in
memory, pruned to what the state still holds on every validation.

Tests: in `notes-sync`, a measured publication is decoded once across twenty
calls, and a payload changed under the same id is decoded again and refused. In
`recovery.rs`, 45 received notes decode 45 times across three checkpoints (255
on the previous code), a reload of the same state decodes nothing, a fresh
process decodes 45, and a payload replaced on disk is refused by the process
that had already verified the original.

## 1.8.10 - remote images can be blocked again from the preview, and allowing them no longer clears the raw-HTML setting

The *Allow remote images* button was the only caller of the trust command in the
whole interface, so once a workspace allowed them there was no way back short
of editing application data. The opt-in is the one thing between a note and a
request to whoever wrote it (ADR-089); a switch that only turns one way is not
a choice the user holds.

**While remote images are on, the preview says so where they are and offers to
block them.** The renderer now returns `Rendered.shown_remote` beside
`blocked_remote`: every remote `<img>` reaches the sanitizer's attribute
filter -- a Markdown image as the element the rewrite pass wrote, a raw-HTML one
as the author wrote it -- so the per-thread collector 1.8.7 added for refused
URLs now records all of them, and the opt-in decides which list they land in.

**`set_markdown_trust(raw_html, remote_images)` is two setters now**,
`set_raw_html` and `set_remote_images`, and the command is
`markdown_remote_images_set(allow)`. The single one assigned both fields every
time, so *Allow*, which meant images, passed `null` for raw HTML and cleared
that workspace's override as a side effect. Raw HTML keeps its core setter and
has no command, since nothing in the interface turns it on.

Tests: a renderer case with a Markdown and a raw-HTML remote image, listed as
shown with the opt-in and as blocked without; a core case that flips images on
and off and finds raw HTML where it was; and the first `Preview` component test,
which clicks *Allow* and then *Block* and checks each call moves only that switch.

## 1.8.9 - a build-script test no longer throws away an uncommitted edit to the Tauri config

`test_stamping_changes_only_the_version_line` stamps `tauri.conf.json`, compares
it line by line, and then put the file back with `git checkout --`. That restores
the *committed* file, not the one the test found. With the 1.8.8 CSP change
sitting uncommitted in the tree, a whole `tools/check.sh` run came back green --
the CSP step had passed before the packaging tests ran -- and left the tree
without the change it had just approved.

It now restores the bytes it read and asserts it did, like its neighbour
`test_stamping_moves_the_fingerprint` always had. Checked by hand: an
uncommitted edit to the config survives the suite. Nothing else under `tools/`
restores a file through git.

## 1.8.8 - the allow-remote-images opt-in shows the image, now that nothing reaches the page without it

Clicking *Allow* on the blocked-images banner turned the placeholder into a real
`<img src="https://…">` and cleared the banner -- and the webview's CSP, whose
`img-src` was `'self' notes-asset: data:`, refused the fetch. The user traded the
one explanation they had for a broken-image icon. It never showed in `tauri dev`,
because the CSP is injected only when Tauri serves the page, not when Vite does.

**`img-src` now also allows `https:`** (ADR-089, owner answer `q_imagens`). The
CSP is per process, so it cannot know which workspace opted in; that is why this
was the third step and not the first. After 1.8.6 and 1.8.7 no remote URL reaches
the page unless the workspace allowed remote images -- a Markdown image becomes a
placeholder and a raw-HTML `<img>` loses its `src` -- so the renderer is the
privacy boundary and the CSP no longer has to be.

**`tools/csp.py` joins the gate and the CI contracts job.** It fails when
`img-src` is anything but those four sources -- plain `http:` or `*` would be a
new decision and needs its own ADR -- and when `ARCHITECTURE.md` §10 prints a
CSP different from the file. It found that on its first run: the page had
been missing `base-uri 'none'` and `http://ipc.localhost` for several versions.

ADR-090 and ADR-094 still said *not yet built* after 1.8.0 and 1.8.1 built them;
their status lines now name the version. `devCsp` is still not declared: the dev
webview is served by Vite, whose hot-reload socket a copy of the production CSP
would refuse, and nothing here could check that without a desktop session.

## 1.8.7 - a remote image in raw HTML obeys the opt-in and shows up in the blocked-images banner

ADR-089 makes the *allow remote images* opt-in work by adding `https:` to the
preview's `img-src` -- and makes that the last of three steps, because a remote
`<img>` in raw HTML ignored the opt-in completely. It loaded whatever the
setting said, held back only by the very CSP that step three opens. Opening it
first would have turned any `<img src="https://…">` in a note into a request the
user never allowed.

**It now obeys `remote_images`**, and a refused one is listed in
`Rendered.blocked_remote`, exactly like a Markdown image, so the banner offers it
instead of the image vanishing without a word. A protocol-relative `//host/…`
is treated as the remote URL it is.

**The review sized the reporting half as an ADR's worth of work** -- it assumed
the rewrite pass would have to pre-parse raw HTML to find the images. It did
not need to. `ammonia` runs the attribute filter synchronously on the thread
that renders, so refused URLs go into a per-thread collector during `clean()`
and are drained right after; and since the filter is a `'static` closure in a
shared builder, there is one builder per value of the opt-in.

Two fixtures in `fixtures/xss/`, both red under the `1.8.6` filter; a test
checks, for each, that nothing loads with the opt-in off, that the URL is
reported, and that it loads with the opt-in on.

## 1.8.6 - raw HTML meets the same URL policy as Markdown, and a tab no longer smuggles an SVG

With `raw_html` on, a note's HTML goes through `ammonia`, and the attribute
filter there applied almost none of the URL policy the Markdown path applies.
Two ways through, each now a fixture in `fixtures/xss/`:

**A tab inside `data:`.** The filter checked `img src` for the literal prefix
`data:`, so `da<TAB>ta:image/svg+xml;base64,…` did not match and fell through to
`ammonia`'s own scheme check -- whose URL parser drops the tab and accepted
`data`. The two disagreed and the permissive one won: an SVG, which is a
scriptable document and not a picture, passed the raster allowlist. The
decision is now made by `url::scheme_of`, which removes whitespace and control
characters before looking for the colon -- the same function the Markdown path
has used since `mixed-case-and-entities.md`.

**`href` was never narrowed.** `<a href="data:text/html;base64,…">` survived
sanitisation with a whole document behind it. Links in raw HTML now go through
`url::classify_link`, and what it refuses loses its `href` and keeps its text.

`notes-asset:` is accepted explicitly, because the filter runs over the whole
rendered HTML and would otherwise strip the images the Markdown pass itself
emits. Whether a *remote* raw image may load is the opt-in's decision, and that
is the next commit.

The suite already declared all of this impossible and nothing exercised it.
Both fixtures fail on the previous filter on their own, under the census that
renders every file with all four combinations of `raw_html` and
`remote_images`; each also has a test of its own.

## 1.8.5 - each sync checkpoint decoded every received payload twice

The sync client checkpoints its state after every receipt -- deliberately, so a
crash loses at most one -- and a pass makes up to twenty checkpoints. Every save
and every load runs `validate`, and `validate` rebuilt the incoming graph with
`transfer::append`, which decodes each payload to enforce the size limit and
then threw the size away; a few lines later it decoded every payload **again**
to add the same sizes up. At the documented ceiling that is on the order of a
gigabyte of base64 and BLAKE3 per pass, under the client lock a concurrent CLI
command also needs.

`append_sized` returns the size it already computed, and `validate` keeps it.
Counted by event: validating a receiver with twelve received publications
decoded **24** payloads and now decodes **12**. The counter is per thread, so the
test reads exactly what it caused while the other sixty run beside it. All 61
recovery tests pass, including the five that used to be intermittent.

**What this does not do.** Validation still runs on every save, over the whole
state: it is the safety net against writing an invalid state, and it stays. The
remaining cost -- one full decode per checkpoint rather than two -- is queued as
R7-10, which would validate each publication once, when it arrives.

## 1.8.4 - a run of closing parentheses after a URL cost quadratic time, and URLs in code blocks counted as links

**The quadratic.** The autolinker trims trailing punctuation from a bare URL,
and trims a closing parenthesis only when it is unbalanced, so a Wikipedia URL
ending in `(disambiguation)` survives. To decide, it recounted every `(` and `)`
in the whole candidate for each `)` it removed: n of them cost n². `https://a`
followed by 40 000 `)` took 2.9 s, and the indexer runs this inside its write
transaction, on anything that arrives by sync, import or paste. The parentheses
are now counted once, and the count follows the characters as they are trimmed.

It is tested for liveness rather than timed (ADR-095): a million `)` finishes in
milliseconds and would need hours the old way, so a regression shows up as a CI
timeout and never as a tight ceiling that flakes.

**The correctness defect, found reading the same function.** `analyse()` -- the
pass behind the index, the knowledge graph and the link review -- did not know
when it was inside a fenced code block, so a URL in one was recorded as a real
link with `in_code: false`. `rewrite()`, the renderer, always knew and never
linkified it; the document and the preview disagreed about the same text. Such
URLs are now recorded and marked `in_code`, as links inside inline code already
were, and consumers that follow only real links skip them. The empty
`CodeBlock` arm the new one made unreachable is gone.

## 1.8.3 - the sync inventory rewrote the whole identity registry once per note

`sync::inventory` built its list by calling `open_note` for every note, and
`open_note` takes the workspace write lock, **loads the whole registry, observes
one note and stores the whole registry back**. N rewrites of a registry that
grows to N, every one of them under the lock that every save in every process
also has to take. Counted: an inventory of 200 notes rewrote the registry
**202 times**, in 1.82 s.

`identify_batch` does the same observation once. **The part that must not
move inside the lock is the reading.** On a 10 000-note workspace, reading and
hashing every file takes seconds, and a save in another process waiting on the
same lock gives up after five and reports `LockTimeout` -- the very failure an
open intermittent in the queue is investigating. So the files are read and
hashed first, outside the lock, and the lock covers only the in-memory
observation and one store. A file that changes in between is caught by the next
reconciliation, as a file that changed a moment after `open_note` returned
always was.

Asserted as an event, not a duration: the same 200 notes now cost at most 4
rewrites (0.08 s), counted by `registry_writes()` from a test binary of its own,
because a process-wide counter read beside parallel tests is the flake `1.7.20`
fixed. A second inventory returns the same identities.

## 1.8.2 - the full-text index stops scanning itself once per note, 33 to 47 times faster

`Index::apply` replaced a note's full-text row with `DELETE FROM fts WHERE
path=?` and an insert. `path` is `UNINDEXED` in the `fts5` table, so that delete
is a scan of the whole virtual table -- once per note, over a table that grows to
every note. Measured before this change, release build, 3 000 notes of about
22 KB: **35.8 s for a cold build and 75.5 s for a forced rebuild.** The repository
generates 10 000 in `fixtures/large`.

**The textbook fix was the expensive one.** Making each `fts` row's `rowid` equal
its `notes` row's would let every delete go by `rowid` -- and existing indexes
have unaligned rowids, so it would force every user to reindex, which the
versioning rules make a minor release: another server signature and another
round of acceptance walks right after `1.8.0`. Emptying the `fts` table at the
start of a forced rebuild was the other shortcut, and it is wrong: a rebuild
cancelled halfway would leave the notes it had not reached out of search for
good, because the next ordinary pass skips notes whose size and mtime did not
change.

**What it does instead.** `plan()`, which every build already calls first, reads
the `path -> rowid` map of the `fts` table in **one** scan, and every delete after
it goes by `rowid`. Without a `plan()` first, the old delete by path still runs:
slow, and correct. No schema change, no reindex. After: **1.08 s cold, 1.59 s
forced** -- 33 and 47 times faster.

The measurement lives in `notes-index/tests/cost.rs`, ignored and printed rather
than asserted (ADR-095). What is asserted is correctness, because a wrong
`rowid` would delete **another** note's text: through a rebuild, an update and a
removal, every note keeps exactly its own words.

## 1.8.1 - a receive barrier that cannot verify its reload now has a way out

Applying received revisions holds a barrier: input is refused and the document
is frozen until the reload after the apply is verified to be the one on screen.
When that verification failed, the window stayed behind the barrier, and the
only button, *Retry safe reload*, could never succeed once the document object
had changed. The owner chose (ADR-094) to keep the barrier and offer a restart
that writes the buffer as an exit draft on the way.

**Why retry could never succeed.** `apply()` read the document **before**
acquiring the barrier, and the barrier admits input while it drains the calls
already in flight. A keystroke, a `Ctrl+S` or a click in the tree during those
milliseconds replaced the document object; the frozen copy was then not the
document on screen, and `acceptSyncReload`, which compares by identity, could
never pass. It now reads the document again once the barrier holds, when nothing
can change it, and repeats the guard: something typed during the drain makes the
apply refuse, with nothing sent, instead of freezing a copy of a document that no
longer exists.

**The way out is one new command, `sync_recovery_restart`.** It writes the exit
draft and restarts **only if the draft was written**; a failure leaves the window
behind the barrier and says why. A clean buffer sends no draft, because it holds
nothing the disk and the applied revisions do not already have.

**Found on the way: from inside the barrier, not even the draft could be
written.** Every IPC call from the frontend goes through `tracked()`, which
refuses while the barrier holds. The new command is exempt the same way
`syncReload` already was, and the exemption is safe because it ends the process.

Four tests. With the pre-barrier read put back, the drain test fails: the apply
is sent with the stale document.

## 1.8.0 - a file whose name is not UTF-8 opens, saves, renames and copies like any other note

A Unix file name is bytes, and one that is not valid UTF-8 -- an old Windows
backup unpacked with cp1252 names, `reuni\xe3o.md` -- was listed under a lossy
spelling with `U+FFFD` in it. No file on disk has that name. The tree still
marked it a note, so it offered a row that answered *not found*; `Ctrl+P`
offered the same dead path; the watcher dropped every event about the file; and
duplicating its folder failed halfway, after part of the copy was written. The
owner's answer (ADR-090) was to make these files work, not to hide or flag them.

**The raw name travels inside the `RelPath`, reversibly.** Each byte that is not
valid UTF-8 is written as `U+FFFF` plus two lowercase hex digits, and a literal
`U+FFFF` as two of them. `U+FFFF` is a Unicode noncharacter: legal in a string,
not something a real name carries. **Every name that is valid UTF-8 is unchanged
byte for byte**, so no stored path, registry entry or sync history moves, and the
`.md` at the end survives, so `is_note` still works. The index, sync and MCP go
on treating the path as an opaque string. `notes-fs::osname` is the only place a
name is encoded (listing, watcher, quick-open walk) or decoded (the jail).

**The decoder is strict because its input can be hostile** -- a path arrives
from sync peers, the REST API and MCP clients. An escape may only stand for a
byte `>= 0x80`, the only kind that can be invalid UTF-8, or `U+FFFF`+`2f` would
decode to `/` and leave the workspace; and a segment must be in its canonical
spelling, or one file would have two paths and its identity, keyed by path,
would split. `RelPath::parse` enforces both, so a malformed escape never becomes
a path.

**Two more places treated the name as text, and building this found them.**
Saving built the temporary file's name with `to_str()`, so such a note opened
and then refused every save with *target has no file name*. Duplicating a folder
joined the display name, which for these files is the lossy one. Both now use
the real name.

Where such a name cannot exist -- Windows names are UTF-16, APFS refuses invalid
UTF-8 -- a synced note with one answers `Unsupported` rather than being
approximated.

Six end-to-end tests on a real `reuni\xe3o.md`: listed, opened, saved to the
same bytes, renamed, copied with its folder, offered by `Ctrl+P`. Six for the
codec, including every byte value in every position and both attack shapes, and
one for the watcher. With the old lossy listing put back, the first test fails
exactly as the review described: `stat .../pasta/reuni\ufffdo.md: NotFound`.

This commit shares `1.8.0` with the identity fix above it: both change the
adapter's surface, and one minor costs the owner one signature and one round of
acceptance walks rather than two.

## 1.8.0 - a note's identity no longer moves onto its neighbour when ext4 recycles an inode

Identity correlation recognises a note that moved outside the application.
Rule 1 matches the vanished note's native id -- the inode -- against the files
that appeared, and on its own that is not enough: **ext4 hands a freed inode
number to the next file created.** A move done file by file -- copy one, delete
it, copy the next, which is what a sync client or a cross-volume move does --
gives each copy the number the previous delete just freed. Rule 1 then attached
each note's identity to its neighbour's content: every `NoteId`, every revision
chain the server holds, one file over, and nothing anywhere said so. Worse than
losing an identity, which at least starts a clean one.

**This was found by CI, not by the review.** A test written in round 6 did
exactly that sequence, passed on the btrfs it was written on -- btrfs does not
recycle inode numbers -- and failed on the ext4 runners. The first reaction was
to rewrite the test so it avoided the sequence; that measured the right thing
for its own purpose, and left the defect standing. This is the defect.

`Stat` gains `born_ns`: the filesystem's record of when the file was created
(`statx` btime on Linux, `st_birthtime` on macOS, the creation time on Windows),
filled only by `stat_at`, which is what correlation reads. **A file cannot be
born after its own last modification**; the registry keeps the vanished note's
last recorded `mtime`; a candidate born after it is a stranger on a recycled
number, and Rule 1 declines it. Rule 2 then correlates by content, which is the
safe direction. Unknown birth keeps the old behaviour. The one false refusal is
a file whose `mtime` was set into the past, and Rule 2 handles that too.

Windows was never exposed -- the NTFS file index carries a sequence number that
changes when an index is reused -- and APFS does not recycle. The test that
reproduces it only reproduces on ext4, so on this machine it passes with or
without the fix; CI's `1.7.17` run is its red-before. A second test fails if the
platform ever stops reporting a birth time, so the guard cannot go inert
silently.

**Why a minor.** `Stat` is what the `FileSystemAdapter` returns, so this changes
its surface, which `docs/versioning.md` makes a Y. R6-26 changes that surface
too and ships in the same minor, pushed together with this commit, so that the
owner signs one server binary and repeats one round of acceptance walks rather
than two (`.loop/ASSUMPTIONS.md`).

## 1.7.28 - three timing assertions become event counts, and one of them never caught its own regression

CI failed on `ubuntu-latest` on two of three recent runs, both times on a
commit that changed only documents, both times on a wall-clock assertion. Round
7's rule is that red CI is the next item, so R7-07 moved ahead of everything
else: without it, green and red stopped meaning anything.

**The one-second ceiling** (ADR-034's first rule) is asserted in two tests. On
code that did not change it measured 15, 295, 1 113 and 185 ms on the same
runner. It is now asserted as its mechanism: the number of directories the open
path reads, which is 2 of 20 962 in `fixtures/deep` and identical for trees of
10 and 120 repositories. **With a synchronous walk of the whole tree injected
into `open_workspace` -- the regression that froze `~/x` -- the open took 38 ms
here, well inside the ceiling.** The timing test would have passed it. The read
count went from 2 to 2 163 and failed immediately.

**The index-while-churning test** asserted that the walk finishes within 120 s
while notes keep being created. Its failures all showed the count still
climbing, which is what a walk that was *not* restarted looks like. It now
counts, at the point of replacement, walks replaced while still running. The
first version of the new test counted walk starts and failed on the legitimate
fresh walk that remembered staleness asks for; counting at the replacement is
what tells the two apart. With the old restart-on-every-change rule put back,
it fails on the first change. It runs in half a second.

**The rate-limit test** sent sixty requests and expected the sixty-first to be
refused; on a slow runner the sixty took longer than the window and it expired
mid-test. The limiter now reads an injected clock, the test freezes it, and it
also asserts what the real clock never could deterministically: at 59 seconds
still refused, at 60 allowed.

The counters are per instance -- `LocalFs` counts listings, the quick-open state
counts walks -- because a process-global counter read beside parallel tests is
the flake `1.7.20` fixed. **ADR-095** amends ADR-080: a timing criterion is
asserted as its mechanism and its time is only published. The two 100 ms
ceilings on `start_watch` and the first `quick_open` stay; they do no I/O on the
calling thread and run at 0.07 ms.

**The fourth "intermittent" was not a timing assertion.** The Windows-only
`control.rs` test has no deadline and no wait; its peer log shows 3 entries
where 4 are expected. It was grouped here by mistake and is now its own item,
R7-09, with a way to diagnose it from CI without a Windows machine. While at it,
`quick_open` stops copying the whole path list on every keystroke just to ask
whether the walk is still running.

## 1.7.27 - milestone 0.4 gets a runbook for the MacBook, written and not yet run

ADR-092 moved the mobile milestone off this machine's firmware. `docs/OWNER-ACTS.md`
gains §4, *Run milestone 0.4 on the MacBook*: the toolchains, the SDK packages
(`platforms;android-36` for the `compileSdk` the Android project declares, an
`android-35` `arm64-v8a` system image for the emulator), the AVD, `tauri android
dev` against the emulator and then a phone over `adb`, and the iOS side -- which
first has to be **generated** on the Mac, because `gen/apple` does not exist in
the repository, and committed.

**It says out loud that it has not been run.** No agent on the Linux machine
reaches the Mac, so every command is the documented path and none of it is
evidence; the first run is what makes `MOBILE-0.4.md` more than a contract. The
NDK version it names is a choice so that runs compare, not a requirement -- CI
builds with whatever NDK the runner carries -- and the page says to record which
one was used.

The UEFI section, §3, stays as the record of why this machine could not run the
emulator, marked superseded rather than deleted; `MOBILE-0.4.md` now points at §4.

## 1.7.26 - an acceptance walk repeats on the next minor, and every page says so

ADR-093 settled what *"repeated on the following release"* means: the next
`X.Y.0`. Read literally, the old wording asked for a walk on every patch, and
round 6 shipped patches minutes apart; read loosely it meant nothing that could
be checked. Seventeen occurrences across eight files now say the next minor: the
acceptance pages' prose and their `Following release` columns, the two walk
scripts in `.continue/` written in Portuguese, and the four index rows. One
occurrence was wrapped across two quoted lines in `ACCEPTANCE-0.7.md` and
survived the first pass. No box was ticked.

## 1.7.25 - 1.6.99 keeps its gap on purpose, and the page says one version per push

The owner decided on 23/09 not to backfill `1.6.99`: a Release dated five days
after the version it names would claim a publication that did not happen then.
`docs/versioning.md` now records the gap and why, and says that the `WOULD
CREATE 1.6.99` line `release.sh --backfill --dry-run` keeps printing is expected
rather than a finding.

**The workflow does not change either**, also by that decision. `release.yml`
calls `--current`, which publishes only the version `version.md` names at the
time -- so two bumps in one push lose the lower one. That is how `1.6.99`
happened, and how `1.7.5` happened again on 22/09 without any carelessness beyond
pushing two versions together. With the workflow left alone, the rule goes where
it can be kept: each version bump is pushed on its own. Commits sharing one
version may still go together.

## 1.7.24 - the owner's answers are written down as nine decisions before anything is built on them

Nine ADRs, 086 to 094, one per decision of direction from the answers of 23/09:
a device is accepted by its credential, one credential per device; retention
never purges on its own and the client warns before the 507; the mobile queue
runs as background work; remote images load over `https`, but only after raw
HTML obeys the same opt-in; non-UTF-8 names are carried as raw `OsString`; the
application's own data can be removed from inside it; milestone 0.4 moves to
the MacBook and a physical Android device; an acceptance walk repeats on the
next minor; a receive barrier that cannot verify its reload keeps the lock and
offers a restart. The operational answers -- install MinGW, run until the queue
is empty, accept the `1.6.99` gap -- are not decisions of direction and are not
ADRs.

**None reverses an earlier ADR**, checked by searching `decisions.md` for
`img-src`, UTF-8, retention and acceptance wording before writing, so this is a
Z bump. Four of them are marked *not yet built* in their status line: an ADR
describes a decision, and the queue is where the building is.

**Writing ADR-086 found a constraint the queue item did not have.**
`docs/security.md` §4.10 says an administrative service binds to loopback or a
private interface, and the sync server is public. The device screen the owner
asked for cannot be "an admin endpoint"; it has to be a user action over the
workspace's own devices, or a surface kept off the public interface, and if
neither works it becomes a question rather than an exception. R7-04 now carries
that.

**The three product questions of 0.6 stop being described as open** in
`.continue/0.6-sync.md`, in the 0.6 row of the queue index, and in `CLAUDE.md`
and `AGENTS.md`, which said the gap was "specified nowhere". What remains there
is specification to write, which round 7 does as R7-04, R7-05 and R7-08.

## 1.7.23 - the gate runs whole again, and round 6's Rust gets its first Windows check

The MinGW C compiler was installed on 23/09, so `tools/check.sh` ran without
`NOTES_NO_WINDOWS_CHECK` for the first time since round 6 began: 36 steps green,
`clippy (windows)` in 16 seconds. Eleven commits between `1.7.9` and `1.7.20`
touched Rust with that step recorded as not run; this is the check they did not
have, and it found nothing.

The `.continue/README.md` row asking for MinGW leaves the index, because the act
it asked for happened -- the queue rule is that an item leaves when the thing
exists. The three rows that said they were waiting for it now point at the round
7 items that will do the work: R7-06 for the updater refusal, R7-07 for the
wall-clock assertions.

## 1.7.22 - the owner's thirteen answers become round 7, and the queue runs until it is empty

All thirteen questions on the board were answered on 23/09, and the answer about
the round itself was *until the queue is empty*. Round 7 is that queue, in one
order: the 29 items round 6 left pending, the seven it had parked -- each now
carrying the decision that unparked it -- and seven new items the answers
created. 45 in all.

**What the answers decided, in the order the queue acts on them.** The MinGW
compiler is installed, so the gate runs whole again and the `reqwest` bump that
waited for it (PR #19) comes back. The decisions themselves become ADRs first,
before anything is built on a decision that exists only in an artifact.
`1.6.99` stays without a Release, recorded rather than backfilled. Acceptance
walks repeat on the next minor. The 0.4 moves off this machine's firmware to
the MacBook, where the Android emulator runs natively on Apple Silicon and the
iOS Simulator lives. The receive barrier keeps its lock and offers a restart
that writes the buffer as an exit draft. Remote images get `https:` in
`img-src`, but only after raw HTML is made to obey the same opt-in -- otherwise
opening the policy turns raw HTML into a beacon. Non-UTF-8 names get carried as
raw `OsString`, which changes the `FileSystemAdapter` surface and is last in the
queue for that reason. Data removal becomes a product action. The crash loop
grows to macOS, Windows and Arch plus a nightly run. Retention never purges on
its own; limits go up and the client warns before the 507. A device is accepted
by its credential, and a screen that lists and revokes devices one at a time is
built -- the server already lists and retires sync devices and revokes by
credential, but only from its command line.

**One item is parked by environment, not by decision:** the background mobile
queue can only be seen running on the MacBook or a device.

**`.loop/SCOPE.md` gains the rule round 6 taught.** After each push, CI on all
four platforms is checked before the next item, and red is the next item. One
diagnostic re-run is allowed, and only with the measurement showing the
measured code did not change.

## 1.7.21 - the loop's state files record that round 6 was stopped at its ceiling

`.loop/STATE.json` and `.loop/STATUS.md` were rewritten by `loop-ctl parar`
when round 6 reached the ten items it was armed for, and the change sat
uncommitted. ADR-083 makes `.loop/` versioned memory, so a round that ended and
a state file that still says it is running are the same kind of disagreement as
a stale document. Nothing else changes.

## 1.7.21 - the one-second ceiling ADR-080 kept on Linux failed on Linux, on unchanged code

ADR-080 took the wall-clock assertion in
`where_the_time_goes_opening_a_workspace_full_of_directories` off Windows and
macOS and kept it asserted on Linux, on the reasoning that the Linux runner was
the stable one. On `1.7.20` it failed on `ubuntu-latest`: `open_workspace` took
**1112.71 ms** against a ceiling of 1000.

**The code it measures did not change.** Between `1.7.18` and `1.7.20` the diff
touches two test files, one document and the changelog. The same function
measured **15.26 ms** at `1.7.18`, **295.42 ms** at `1.7.19`, **1112.71 ms** at
`1.7.20`, and **184.89 ms** when the failed job was re-run once as a diagnostic.
A seventy-fold swing with no production line changed is the runner, not the
code -- and it is the same shape as the three Windows-only intermittents already
in `.continue/README.md`, now on the platform that was meant to be immune.

Recorded on that row, which already says the fix for all of them is one
movement: stop measuring time and measure the event. This entry changes no
test; it moves the evidence to where the next person deciding will read it.

## 1.7.20 - a test of a process-wide counter ran beside tests that move the counter

`1.7.18` put CI back to green on Ubuntu, macOS and Arch. Windows stayed red, on
the construction-count test that `1.7.14` added: it expected one `WikiLookup`
build and saw **two**.

The counter is a process-global `AtomicU64`, and the test read it before and
after one `reference_preview`. Cargo runs the tests of one binary on parallel
threads, and `knowledge.rs` holds other tests that build lookups of their own --
on the Windows runner one of them landed between the two reads. Linux had simply
never interleaved them. It is the flake shape `1.7.14`'s own entry said it was
avoiding by counting events instead of milliseconds: an event count is only
deterministic if nothing else can produce the event while it is being counted.

The test now lives alone in `tests/wiki_lookup_builds.rs`. An integration-test
file is its own process, so nothing else can move the counter. The production
code is unchanged.

## 1.7.19 - the owner-acts page said the server key did not exist, five days after it did

`docs/OWNER-ACTS.md` §1 said *"Confirmed today: `server/cotenant/notes-server.pub`
does not exist yet."* The key was committed in `1.7.1` on 18/09, and `1.7.0`
carries a `.minisig`. That page is the one an agent reads to decide what is
still the owner's to do, so a stale "not done" there puts a finished act back on
the owner's desk.

The section now carries a dated note saying the once-ever half is done and that
what recurs is signing each minor -- the next is `1.8.0` -- and the sentence
naming `1.6.0` as the version to sign says it was true then. Both original
sentences stay, as the other dated corrections in this repository do.

Found while listing the owner's open acts for the board, not by any check. The
class is R6-34's: an `ACTIVE` page asserting a state the repository has moved
past.

## 1.7.18 - the intermittent row in the queue index stops trusting a count over a shared message

`.continue/README.md` carries an open investigation into an intermittent
`ApplicationBlocked` in `stage_receiver_edits`, and its evidence was *five tests
with "timed out waiting for the workspace write lock" against two with the
capture guard*, concluding the lock variant dominates and that the next step is
to measure how long the write lock is held.

`1.7.10` found that sentence emitted from four places, and only one of them is
that lock. The count was taken over the message, so nobody knows how many of
the five were the write lock at all. The row now says so, and says that the next
occurrence arrives already discriminated by `LockWait` -- measuring the hold
time of the write lock is only worth doing if it says `WorkspaceWrite`.

This is the "a document made stale by a change is fixed in the same pass" rule,
applied one version late: `1.7.10` changed what the row's evidence meant and did
not touch the row.

## 1.7.18 - three parked items release the half that never needed the owner

Round 6 parked seven items as `- 🔒` because fixing them needed a product
call. Three of those were only **half** a product call. The sanitizer fix in
R6-23 is the same whether remote images stay or go; the `0700`/`0600` modes in
R6-27 do not depend on how a user removes the data; and the three-line exit-code
check in R6-30 does not depend on whether CI grows to four platforms. Holding the
mechanical halves behind a question that does not touch them is how a queue
stops moving without anyone having decided anything.

They are now `R6-23a`, `R6-27a` and `R6-30a`, pending. The parked originals keep
only the part that is genuinely the owner's.

**R6-35 also gains a measured case.** `1.7.5` and `1.7.6` went out in one push,
`release.yml` calls `release.sh --current`, which publishes only the version at
the top, and `1.7.5` was left with no tag and no Release -- the same mechanism
behind the `1.6.99` gap, reproduced without any carelessness beyond pushing two
bumps together. It was published by hand on 23/09 with `--current` at its own
commit, then `--current` at `origin/master` to put the `Latest` badge back;
`--backfill` would also have published `1.6.99`, which is still the owner's
decision.

## 1.7.18 - two tests from round 6 measured the disk they were written on, and CI was red for five pushes

**`master` was red in CI from `1.7.13` to `1.7.17`, and nobody looked.** The
local gate was green each time; the CI's four platform jobs were not, and
checking them after pushing was not part of the loop. Both failures were tests
written in round 6, both assumed something true of this machine's disk, and in
both the code under test was right.

**The case-probe test assumed a case-sensitive tempdir.** True on the btrfs it
was written on, false on APFS and NTFS -- so on macOS and Windows the probe
answered `Some(true)`, correctly, and the test demanded `Some(false)`. The defect
`1.7.13` fixed is the probe answering `None`; the test now asks the filesystem
whether `Nota.md` resolves and requires the probe to agree, whatever the answer.

**The hash-budget test interleaved copies and deletes, and ext4 recycles
inodes immediately.** Copy `n00`, delete `n00` -- freeing inode X -- copy `n01`,
which is handed X. Correlation's Rule 1 matches on the native id alone, so it
gave `n00`'s identity to `sub/n01.md`, and so on down the chain. btrfs does not
recycle inode numbers, which is why it passed here. The test now copies
everything before deleting anything, so it measures the budget and nothing
else.

**That second failure is a real defect, and an older one than this round.** A
cloud client or a cross-volume move that goes file by file on ext4 produces
exactly that sequence, and Rule 1 then **swaps** identities between notes --
worse than losing one, because each note inherits the revision chain of a
different note's content and nothing signals it. It is in the queue as R6-43,
with the CI log as its reproduction.

## 1.7.17 - Ctrl+P reported a complete list of notes while a note was missing from it

Both cache invalidations in `reconcile` sat behind `if !events.is_empty()`. That
guard is not what either ADR says, and it is not equivalent to them, because
**`Created` is suppressed on a full scan by design** -- and
`apps/notes-app/src/stores/sync.ts` polls `reconcileAll` every five seconds with
`full = true`.

So on a workspace with no watch -- a network mount, an exhausted inotify table,
the SAF backend of 0.4 -- a note written by another program produced no event
and dropped nothing. `Ctrl+P` kept answering from the list captured when the
workspace was opened. The part that makes it a defect rather than a delay is
that `QuickOpen.building` was `false`: the palette reported a **complete** list
that was missing notes, so there was nothing to tell the user to wait. The
failing test says it exactly -- `indexed: 2, building: false`, with three notes
on disk.

The content index escaped only because `IndexControls.tsx` runs `indexStart`
every ten seconds. That is a UI timer, not a guarantee of the core, and any
other reader of `index_status().stale` -- the `partial` flag of `word_hits`, for
one -- was told a result was complete when it was not.

**ADR-032 is ACTIVE** and says the cache drops on *"any reconciliation tick"*,
accepting the coarseness in as many words. **ADR-034 amends it with exactly one
qualification**, that a walk still running is not restarted. `!events.is_empty()`
was a second one, introduced in the same commit that wrote ADR-034 and recorded
nowhere.

Restoring ADR-032 literally would put the background walk on a five-second
treadmill over a folder that has not changed -- a cost that ADR accepted when
ticks came from a watcher and nothing polled. The tie-breaker is the number the
full walk already has: a tree with a different number of paths is a tree the
cache does not describe, and vanishing still arrives as an event. **ADR-085**
records that, because replacing one unrecorded qualification with another would
be the same mistake.

`clippy (windows)` did not run: no MinGW, which is `sudo`.

## 1.7.16 - the watcher's event loop followed symlinks and never descended

Two asymmetries against the initial walk, both inside one `if`, and the walk
forty lines below gets both right.

**`p.is_dir()` follows symlinks.** A symlinked directory dropped into the
workspace was given a watch. ADR-019 says symlinks and junctions are not
traversed, and the walk calls `symlink_metadata` with a comment saying exactly
why.

**And it watched that one directory without descending.** Moving an existing
tree into the workspace is **one event**, for its top directory. Every folder
nested inside it stayed unwatched -- silently, with no degraded flag and no
counter moving -- until something else triggered a full scan. For a workspace a
sync client writes into, that is the common shape, not the exotic one.

The event loop now calls `add_watches_below`, the routine that already handles
descent, the watch-table limit, per-directory error accounting, and
cancellation through the same `stopped` channel -- so a large moved-in tree does
not pin the event loop past the workspace being closed.

**The first version of this fix was wrong, and the new tests caught it.** A
directory event means "something happened in here", not "this is new", so
descending on every one of them re-walked the whole workspace on any change at
the root. The loop now keeps a set of directories that already carry a watch,
seeded by the walk, and descends only into one it has not seen.

Two tests in `watch_walk.rs`, both red against the previous event loop.

`clippy (windows)` did not run: no MinGW, which is `sudo`.

## 1.7.15 - running out of the hash budget and finding no match gave the same answer

Rule 2 of identity correlation hashes same-size candidates to recognise a note
that moved. Its loop `break`s when the budget is spent, which leaves `matches`
empty -- and empty falls through to *"Rule 3, by omission"*, which **removes the
record** and emits `Removed`. Undecided and absent were the same value.

**The damage is identity, not bytes.** A move the filesystem performed as
copy+delete rather than `rename(2)` -- a cloud client, a cross-volume move, a
backup restore, an editor that writes-new-then-deletes, or Windows answering
`native_id: None` on a volume with no file index -- comes back as a brand new
note with a brand new `NoteId`. Its revision chain detaches from the server's
history, the old record sits `missing` waiting for a deletion the user never
asked for, and `stage_receiver_changes` can no longer recognise the move
because it matches on `previous.local.note_id`. ADR-005 exists to prevent this.

**It does not need a large workspace.** The budget is spent per same-size
candidate *per vanished note*, so it can run out inside a single `correlate`
call: reorganising a few dozen notes at once is enough, with nothing modified
beforehand.

`ran_out` now separates the two. Undecided keeps the record and calls
`Recon::queue`, so `reconcile` reports a non-zero `queued` and the next pass
finishes the correlation with a fresh budget. **That is also what makes the
drain loop in `sync::inventory_using` mean what its comment claims** -- it was
written to wait for exactly this, and has been watching a queue correlation
never wrote to.

The test moves 30 same-size notes by copy+delete and drains the way
`inventory_using` does. Before this commit it fails on the third note with a new
`NoteId`.

`clippy (windows)` did not run: no MinGW, which is `sudo`.

## 1.7.14 - a link review rebuilt the workspace's wiki index once per link

`knowledge::candidates(&paths, target)` builds a whole `WikiLookup` -- two
`BTreeMap`s over every note in the workspace -- and answers one question with
it. `references.rs` called it from inside the loop over every wiki link of every
indexed document, at two separate call sites. The work was notes x documents x
links.

**It is invisible in the tests because every unit fixture here has one to three
notes**, and it is exactly the size the project claims to support that it
explodes at: `fixtures/large` generates 10,000. The correct shape already
existed three files away -- `knowledge.rs` builds one `WikiLookup` and keeps it
for the whole graph pass.

The lookup is now built once per review. `candidates` stays for the caller that
genuinely asks once, `wiki_candidates`, and says so.

**The test counts constructions, not milliseconds.** A wall-clock ceiling is the
shape that has produced three separate Windows flakes in this repository, and
the number of passes over the workspace is what actually changed. With 12
documents of 8 wiki links each, the counter goes from **109 to 1**.
`knowledge::wiki_lookups_built()` stays as the regression guard.

`clippy (windows)` did not run: no MinGW, which is `sudo`.

## 1.7.13 - the case probe gave up on the first entry it could not flip

`probe_case_insensitive` walks the root looking for an entry whose case can be
flipped, and asks the filesystem whether the flipped name resolves to the same
file. Inside that loop stood `let flipped = flip_case(&e.name)?;` -- and `?` on
an `Option` returns from the **function**, not from the iteration. The first
entry with no cased character ended the whole probe as inconclusive, and the
caller resolves inconclusive to *insensitive*.

An ordinary ext4 workspace was therefore treated as case-folding, which makes
`create` refuse `Nota.md` beside `nota.md` against a filesystem that is perfectly
happy to hold both. The direction is the safe one -- D-01 chose it deliberately,
because the opposite lets a create pass its collision check and overwrite a note
-- so this is a refusal, not a loss. It is still wrong, and on a common shape.

**The doc comment above the function already described the intended
behaviour**: *"an empty root, or one where **no** entry has a cased letter"*.
Only the code stopped early. It is now a `let ... else { continue }`.

**Worth recording, because it is why this survived review:** a note cannot
trigger it. `.md` is itself cased, so `flip_case("2026-09-22.md")` answers
`Some("2026-09-22.Md")`. The first test written for this passed with and without
the fix for exactly that reason. The real shape is a **directory** -- a folder
named for a year, or named in a script with no case -- and the test now uses
`2026/` and a CJK name, red before the change and green after.

`clippy (windows)` did not run: no MinGW, which is `sudo`.

## 1.7.12 - the two stores holding the only copy of what the user typed called unreadable "absent"

`drafts::read` answered `Ok(None)` for a header that did not parse, and
`conflicts::list` skipped a sidecar that did not parse with a bare `continue`.
Every other state file in the crate goes through `state::load`, which checks the
schema before the body, refuses what is ahead and copies aside what is behind.
These two do not -- and they are the two that hold text no one can reproduce.

**For a draft, "absent" is the answer that deletes it.** The caller opens the
note as though nothing had been recovered, the user types, the confirmed save
calls `drafts::discard`, and `discard` removes the file by path without ever
having read it. `drafts.rs` says, three lines above that function, that a draft
is the only copy of something the user typed and that no cleanup touches it.

`read` now returns `StateUnreadable` for a present-but-unparseable draft and
`SchemaAhead` for one a newer build wrote -- using the `SCHEMA` constant that
replaces the literal `1` no code ever read. **And `discard` no longer destroys
what it could not read**: it renames it to `.draft.unreadable` and returns. The
guard in `read` should mean that never happens, but `discard` is the call that
does the destroying and the cost of being wrong there is asymmetric. It is the
same choice `conflicts` already makes at its 200 MB mark, where the application
says so and deletes nothing.

**A conflict sidecar that does not parse used to make its snapshot invisible**
while the bytes it points at stayed on disk -- unlisted, uncounted against the
budget, unreachable from the UI. `Conflicts` now carries `unreadable`, so a
count can be shown instead of a snapshot silently not existing.

Three tests. `clippy (windows)` did not run: no MinGW, which is `sudo`.

**Noted, not fixed: nothing in `apps/notes-app/src` reads
`WorkspaceInfo.read_only`.** Its only consumers are two assertions in
`protocol.rs`. A workspace that opened read-only behaves like a normal one until
the first write fails, and that is now true of two different reasons. It is in
the queue as R6-42.

## 1.7.11 - losing the identity registry was indistinguishable from never having had one

`state::load` answers `Loaded::Fresh` for a state file that is not there, and
`open_workspace` turned that into an empty `Registry` -- the same branch a brand
new workspace takes. No warning, not read-only, and the line below wrote that
emptiness over the absence.

**What that costs is every `NoteId` in the workspace.** The next reconciliation
mints a new identity for every note, so each `drafts/<old-id>.draft` becomes
unreachable at that moment, permanently: `open_note` looks up the current id,
and a draft is the only copy of something the user typed -- `drafts.rs` says so
itself, and says nothing ever prunes it. The sync history detaches from the
server in the same instant, which is what ADR-005 exists to prevent. The
invitation is in our own documentation: ADR-004 says `.notes` holds only what
can be rebuilt and must be deletable, so deleting it to force a reindex is a
reasonable thing for someone to do after seeing a 108 MB `index.db`.

`TooNew` was always handled carefully -- read-only, and the schema number
carried so a message can say how far ahead. Disappearance was not handled at
all. The workspaces index already knows the difference and was not asked: a root
it still lists, with no registry, is damage, not a new workspace. It now opens
read-only with `WorkspaceReadOnly::IdentityLost`.

**`WorkspaceInfo.read_only` is one field again.** It was a `bool` beside an
`Option<u32>` that had to agree with it -- the shape `LockWait` was introduced
to remove one version earlier -- and the second reason had nowhere to go in that
pair. It is now `Option<WorkspaceReadOnly>`, which cannot disagree with itself.

**The pre-SQLite `registry.json` is retired once the database holds the
truth.** Since the migration, `store` writes only `registry.db`, while `load`
still falls back to the JSON when the database is missing. That fallback is the
migration and is correct exactly once; leaving the file afterwards leaves a copy
nothing writes and the loader still trusts. A restore that brought that JSON
without the database would revive pre-migration identities and drop everything
minted since, silently. `.json.bak-1` is still written first and is the copy
meant to survive.

Four tests, and `clippy (windows)` did not run -- no MinGW, which is `sudo`.

## 1.7.10 - one sentence for four different waits, and an open investigation counting it

`CoreError::LockTimeout` carried the message *"timed out waiting for the
workspace write lock"* and was produced from four places. **One of them is that
lock.** `activity.rs` raises it from `try_lock` and `try_lock_shared` on the
activity state file -- a different file, in a different module, and a `try`, so
nothing was waited for at all. `sync.rs` raises it when reconciliation has not
settled after 201 passes, which is not a lock in any sense.

**This is not tidiness.** `.continue/README.md` carries an open investigation
into an intermittent test failure, and its evidence is that exact string:
*"cinco testes com `timed out waiting for the workspace write lock` contra dois
com o guard do capture"*, concluding that the lock variant is the dominant one
and that the next step is to measure how long the write lock is held. A count
over a message that several unrelated waits share measures the message, not the
wait. Those five occurrences were never established to be the same thing.

`LockWait` now names the three lock waits and `NotSettled { passes, queued }`
takes the fourth out of the variant entirely. Both still map to 503 `busy` at
the server and to `Error::Busy` in the sync client, so nothing downstream
changes shape -- what changes is that the log can tell them apart.

**The type immediately found two tests asserting on the wrong lock.**
`an_exclusive_open_session_applies_and_reloads_clean_notes` and
`shared_sessions_cannot_apply_or_upgrade_away_their_lease` read as though they
covered the workspace write lock; they exercise the activity lease, shared and
exclusive respectively. While one fieldless variant covered both, there was
nothing in the assertion that could have said so.

**And `lock.rs` had a contention test that never contended.** It called
`acquire` twice and asserted nothing -- and `acquire` takes no lock, as the doc
comment three lines above it says: the lock is taken inside `with`. It could not
have failed. It now enters both critical sections.

**`clippy (windows)` did not run** -- no MinGW C compiler, and installing one is
`sudo`. The other 35 steps are green.

## 1.7.9 - a PDF the parser cannot model took the whole application with it

ADR-068 says to refuse a malformed or unsupported PDF without guessing.
`pdf_extract` handled `Err` and nothing else -- and `pdf-extract 0.12.0` does not
return `Err` for what it does not model. It panics.

**Measured, and wider than reported.** `encoding_to_unicode_table` matches
exactly `MacRomanEncoding`, `MacExpertEncoding` and `WinAnsiEncoding` and calls
`panic!` on everything else, so `/StandardEncoding` -- an ordinary Type1 font
declaration -- is enough. A probe run against a 608-byte fixture and then
removed: `panicked at pdf-extract-0.12.0/src/lib.rs:359: unexpected encoding
"StandardEncoding"`. A predefined non-Identity CMap, which is most CJK
documents, panics a few hundred lines further down, and that one file carries 31
`panic!`, a `todo!` and 42 `unwrap()`.

**Where it panicked is what made it fatal.** As a plain `#[tauri::command]` this
ran inline on the webview thread, inside WebKitGTK's `extern "C"` scheme
callback. The workspace does not set `panic = "abort"`, so the unwind crossed
that FFI frame and the process died -- taking everything typed since the last
750 ms debounce in **every** open tab, with the `beforeunload` handler that
writes the exit draft never running. Refusing an unreadable PDF should not cost
the user their other notes.

`command(async)` moves the parse off that thread, which also stops a 32 MiB file
freezing the window, and `catch_unwind` in a small `extract_or_refuse` turns the
panic into the `Unsupported` refusal ADR-068 already specified. Two tests, and
`fixtures/pdf/standard-encoding.pdf` with a README saying why a PDF that exists
to be refused is worth keeping.

**`ACCEPTANCE-0.3.md` gets K16.** What that row checks is that the window is
still there afterwards, and no unit test stands in for that.

**One gate step did not run: `clippy (windows)`.** There is no MinGW C compiler
on this machine and installing one is `sudo`. The other 35 steps are green.
Nothing in this change is platform-specific, but round 4's rule is that
`NOTES_NO_WINDOWS_CHECK=1` only covers a commit that does not touch Rust, and
this one does -- so it is recorded here rather than worked around quietly.

## 1.7.8 - the frontend dropped the save the core would have queued

`editor.ts` held a module-level `inFlight` boolean and returned early while it
was set. Its comment cited `ARCHITECTURE.md` §5 -- which says *"saves are queued
per document inside the core; at most one save per document is in flight"*. The
core **queues**. The boolean **dropped**, and it dropped globally rather than per
document, so the comment named the section the code contradicted.

**Two ways that lost text.** `leaveCurrent()` awaited `save(true)`, the flush
returned immediately because an autosave was running, and the caller replaced
the document on the strength of that return. The autosave then landed, saw a
different `noteId`, and did nothing -- so everything typed after it left existed
only in the object that had just been replaced: no draft, no error, no banner.
Separately, the autosave debounce is one-shot; a timer that fired mid-save
returned and nothing re-armed it, so the buffer stayed `pending` until the next
keystroke, and with no next keystroke, forever. That second one needs no race at
all, only `note_save` taking longer than 750 ms.

**The flag is now a chain.** A queued save runs after the one ahead of it and
re-reads the buffer when its turn comes, so it sends the text as it is then
rather than as it was when the call was made. The `noteId` travels with the
call: a save overtaken by a tab switch refuses instead of writing the previous
note's text into the current one. A save that threw still lets the next one run.

**`leaveCurrent()` now treats the draft as the floor.** The flush returning is
not the buffer being on disk -- it refuses under the sync barrier, it fails on
I/O, and it lands stale when the user typed during it -- and the tab is replaced
either way. It re-reads the document after the await and writes an exit draft if
anything is still dirty, which is the guard `reviewedMove` already applied
before acting on a buffer it had not flushed itself.

Seven tests across `stores/editor.save.test.ts` (new) and `stores/tabs.test.ts`.
Four are red before this commit; the other three are regression guards that
would have passed for the wrong reason.

## 1.7.7 - the store held the restored draft and the screen kept the text from disk

`resolveDraft` is the button that says "Restore". It reached the core, got the
recovered text back, put it in the store -- and the screen did not change. The
banner did not go away either, because the core only clears `opened.draft` on
the `Discard` branch. So the user clicked Restore, saw nothing happen, typed one
character, and the autosave wrote the text **from disk** over the note while
`drafts::discard` deleted the recovery. The work was destroyed there, with no
error and no copy in `conflicts/`.

**The mechanism is one line of `fromOpened`.** It builds every field from the
core's answer, `externalRev` included, so the counter went back to `0` -- and
`EditorBody` dispatches into CodeMirror only when that counter *changed*. Zero
to zero is not a change. The view kept its document, the store held another, and
every existing test passed because every existing test asserts on the store.

**Three call sites had it, not one.** `docs/` said the other two escaped by
accident -- one changes `readOnly`, the other is reachable only with the editor
unmounted. With the editor mounted and `readOnly` unchanged, `resolveConflict`
and `convertEol` fail exactly the same way; the new test fails on all three
before this commit. Two further call sites, `reloadFromDisk` and
`acceptSyncReload`, carried the counter forward by hand and were right. That is
the shape: a rule implemented on two paths out of five. All five now go through
one `replacing` helper, so the sixth cannot be written without it.

**`Editor.test.tsx` is new, and it is the first test here that reads
`view.state.doc`.** Asserting on the store is what let this ship: the store was
correct the whole time. Five cases, all red before the change and green after.

## 1.7.6 - the review of 21/09 enters the queue whole, and the board it reports to is alive again

A twelve-dimension review of this repository ran on 21/09 against `1.7.4`: 62
raw findings, each handed to an adversarial verifier instructed to refute it,
46 surviving, 16 dead. After merging duplicates, 41 findings are loaded into
`.loop/QUEUE.md` as round 6 -- 34 as `- [ ]`, 7 as `- 🔒` because fixing them
needs a product call only the owner can make.

**They are ordered by impact x likelihood x cheapness of the fix, and the
numbering is the order of attack** rather than the order they were found. Six
cross-cutting themes are written at the head of the round, because nearly every
item is an instance of one and fixing an instance without seeing the pattern
leaves its twin in place: what the user typed is less protected in the frontend
than in the core; a quadratic shape hidden behind a loop, invisible in a
three-note fixture; one signal for many causes, so the next incident instruments
the wrong path; a rule that holds on one path and not its twin; a green control
that fails in the direction it exists to catch; and the publication chain.

**The board `.loop/SCOPE.md` points at had stopped existing.** Read from
outside, `7PjQHdRBS4t2wSJZWA8ZLR` answers that there is no such artifact,
collection or document -- so every blocked item this round would have filed
against it would have gone nowhere, silently, which is the same failure the
review found in five other places. The scope now names the live board, whose
`tasks` collection carries one row per item of this round, and states that
keeping it current is part of the item rather than a step after it: `fazendo`
when picked up, `feito` with the version that carried it, `bloqueado` with what
was measured. A committed item the board still shows pending is the defect, not
the bookkeeping.

No code was changed by this commit; the review itself changed nothing.

## 1.7.5 - the round has no clock, and an item only the owner can decide leaves the queue

`.loop/loop.sh` tracked two changes in `loop-ctl` that had been sitting
uncommitted in the tree: a round no longer takes a duration as a ceiling, and a
queue item that waits on the owner is written `- 🔒` instead of `- [ ]`.

**The duration stopped being a ceiling, so the default stopped making sense.**
Nothing ends a round on the clock any more; the number that used to be enforced
is now a production target that gets measured. The old `DURACAO="${DURACAO:-6h}"`
therefore invented a figure nobody asked for and put it on the panel as if it
meant something. Omitting it now means no target at all, and the panel counts up.

**The session binding stopped being a refusal and became a question.** It still
never guesses -- the blind adoption that bound a round to the chat the owner had
open to triage PRs is gone for good -- but `--escolher-sessao` lists this
repository's sessions and asks which one drives the round, printing each one's
config profile so personal work is told from company work on one machine. With
no terminal to ask (cron, CI, a pipe) it still refuses. What changed is the cost
of saying it, not who says it.

**`- 🔒` is the third state the queue was missing.** The hook hands out the
first `- [ ]`, so an item blocked on an owner act sitting at the top of the queue
spends a turn per stop reporting that nothing happened. `- [x]` was wrong for it
too: the work is not done. The two parked items -- the `reqwest` bump waiting on
MinGW and the Android emulator waiting on a UEFI setting -- now carry it.

## 1.7.4 - a fifth test on the lock timeout, and the ratio is now five to two

`a_second_receiver_move_before_confirmation_preserves_the_whole_history`
(`recovery.rs:2323`) failed once in this round with
`ApplicationBlocked { cause: "timed out waiting for the workspace write lock" }`,
and passed on the next full run. No Rust was touched, again.

That is five tests on the lock timeout against two on the `capture` guard.
`1.6.100` recorded the first as a second path beside the known one and `1.7.0`
called it the dominant one at four to two; five to two is not a new conclusion,
it is the same one getting harder to read as a coincidence. Recorded because a
count that keeps climbing in one column is the measurement, and the row is the
only place it accumulates.

## 1.7.4 - the server binary is verified on the host, and the queue item goes

`ADR-081` shipped its code at `1.6.0` and then waited five weeks for the one
thing code cannot do for itself. It is done, and the whole chain ran:

| Step | Result |
|---|---|
| `sign-server-release.sh init` | pair generated, private half password-protected at 0600 under a 0700 directory, and **a different key from the updater's** |
| public half | committed at `1.7.1` as `server/cotenant/notes-server.pub` |
| `sign-server-release.sh 1.7.0` | `.minisig` attached to the release |
| verified from outside | checksum `OK`, `Signature and comment signature verified`, trusted comment naming `tura-notes 1.7.0 notes-server x86_64-linux` |
| deploy on the host | `✓ assinatura confere com a chave fixada` · binary installed · service restarted · `/healthz` answers |

**Both refusals on the way were the design working.** The first deploy stopped
at *"sem chave pública fixada"*, which is the ADR's whole sentence — a deploy
that cannot verify changes nothing. The second stopped at *"minisign não está
instalado neste host"*, which is the same rule one layer down: a host with no
verifier does not get to skip verifying.

The queue row leaves with this commit, which is the only way a row is allowed
to leave. What it described — a server binary installed only after proving it
came from us — now exists and has been watched happening.

## 1.7.3 - the payload was half AppleDouble, and no macOS tool would say so

The update failed again, and this time **it failed forward**. The barrier let go
at `1.7.0`, the plugin was reached, the download ran, and the install died where
it should have died months ago — with the error printed underneath, verbatim:

```
failed to unpack `._Tura Notes.app` into `/var/folders/…/tauri_updated_appc202P6/`
```

`build-local.sh` built the payload with `tar -czf`, and macOS `tar` writes a
`._name` AppleDouble sidecar for every entry carrying extended attributes. Of
the twenty entries in the published tarball, **ten were `._*`**, and the first
one in the archive is the one the updater named.

**It hid because no macOS tool will show it to you.** `tar tzf` reads those
sidecars back, merges them into xattrs and lists only the real files — which is
exactly what this session did to verify the `1.6.97` payload, and it reported a
clean archive. `python3 -m tarfile`, which does no merging, reports ten.

**And it hid for a second reason, which is the better lesson.** A manual install
uses macOS `tar`, so it merges and works. The in-app updater uses the Rust `tar`
crate, which does not merge and treats `._Tura Notes.app` as a file to create.
Every hand install in this session succeeded and every in-app update failed, on
the same bytes — two paths disagreeing about what was in the archive, with the
one people used to check being the one that could not see the problem.

`COPYFILE_DISABLE=1` on the build, and `prepare()` refuses an archive carrying
AppleDouble entries before it signs anything — the check reads the archive with
`tarfile` rather than asking the platform, because asking the platform is how
this shipped.

**Two of my own mistakes, both the same shape.** The first version of the build
assertion passed with the fix reverted: I had appended the new test class
*below* `unittest.main()`, so it was defined after the runner had already
collected, and four tests never ran while the output said `OK`. The second was
testing that `reject_apple_double` works rather than that `prepare` calls it —
the function existing is not the net. Both are now proved by reverting: moving
the class back makes the count drop, and removing the call fails.

## 1.7.2 - the application always remembered; only the form forgot

Reported twice, sharpening each time: *"toda vez que atualizo estou precisando
inserir os dados novamente"*, then *"estou tendo de reconfigurar toda vez que
abro o app"*, with the design to fix it — keep the credential somewhere private
and take it off the screen once it is set.

**The first thing to say is that the diagnosis was half wrong, and the disk
says so.** The draft this panel started keeping at `1.6.102` is there:
`tura-pair-draft`, 558 bytes, written the same afternoon, and the owner's own
screenshot shows the fields filled. What does not come back is not the form —
it is the *connection*, because there has never been one. The panel still reads
`Device sync · Disabled` and *"Still needed before pairing: close the
workspace"*. Nothing was lost; the same unfinished setup was being repeated.

**And the second thing is that the design asked for already exists, unread.**
`SyncConnection` is persisted to `sync-control.json` in the application's data
directory and holds the queue folder and the credential path. The queue's own
`Store` has held the source folder, the mode and the endpoint — origin,
workspace, scope — since the pairing wrote them; `validate_connection` has been
reading them on every load to check them. Every field of that form was already
on disk, in two places, put there by the application itself. The panel simply
never read any of it back, so the one place those values existed *for the
reader* was a form, and a form empties.

`DeviceSnapshot` gains `paired`, built from what the store already answers, and
lenient on purpose: an endpoint the queue cannot read back costs a summary, not
a status call. Once paired the panel says **what it is paired to** — server,
workspace, source, queue, scope — and the six inputs go away behind *Change
connection…*. The credential is listed **by name, never by path**: the
application remembers where it is, and the panel has no reason to keep its
location on screen after it has been chosen. That is the "tirar da vista"
without the app taking custody of a secret it does not need to hold.

`mode` is deliberately not seeded. The store keeps the coarser upload/receive,
which cannot say which of the three the owner picked, and guessing would be a
worse answer than the one already in the field.

**A mistake worth keeping:** the seeding first went into `refresh()`, which runs
after a button press — while `poll()`, which runs on mount and every fifteen
seconds, is the one that actually delivers the snapshot on launch. So it seeded
for one of the two ways a snapshot arrives, which is the shape of the bug it
was written to end. It is an effect on the snapshot now, where both paths land.

## 1.7.1 - the pinned public key, so the deploy has something to verify against

The deploy of `tura.samirhv.com.br` refused at 16:04, and refusing was the whole
point: *"sem chave pública fixada em server/cotenant/notes-server.pub"*. The
server is running `1.6.0`, the target is `1.7.0`, and
[ADR-081](docs/decisions.md#adr-081--the-server-binary-is-signed-with-a-key-ci-never-holds-and-a-deploy-that-cannot-verify-changes-nothing)
says a deploy that cannot verify changes nothing.

The reasoning is worth restating where somebody will read it. `deploy-server.sh`
fetches the tarball and its `.sha256` from the same URL, and `build.yml` produces
both in the same step on the same runner. Anyone able to serve a different
tarball is able to serve its digest. The checksum answers *"did it arrive
intact?"* and nothing else.

The owner generated the pair — `minisign -G`, password-protected, private half
at `~/.config/tura-notes/notes-server.key` in mode 0600 under a 0700 directory,
**a different key from the updater's**, because one key pushing both desktop
updates and server binaries is one compromise with two blast radii. This commit
carries the public half, which is the only half that was ever going to be in
here.

What remains is the signature itself: `tools/sign-server-release.sh 1.7.0`,
then a pull on the server and the deploy again. The derived target is `X.Y.0`,
so this bump to `1.7.1` does not change which artefact gets signed.

## 1.7.0 - the lock timeout is the dominant intermittent, not the exception

Two more tests fell to it while this round was in the gate, in a run with no
Rust touched at all: `ordinary_receiver_capture_preserves_remote_races_for_explicit_resolution`
and `receiver_recapture_reserves_resolution_capacity_without_discarding_history`,
both `ApplicationBlocked { cause: "timed out waiting for the workspace write lock" }`.

That makes **four** tests on the lock timeout against two on the `capture`
guard. When `1.6.100` recorded the first one it read as a second path beside
the known one; four to two reads as the main path, with the guard as the
smaller case. It also showed up on a machine running builds and gates at once,
which the queue row now says, because it is the difference between a race and
a budget that is simply too short under load.

The row's next step changes with it: measure how long the write lock is held
during `stage_receiver_edits` before hunting for something that never releases
it.

## 1.7.0 - the barrier could never become free, only happen to be

Reported for weeks, fixed twice, still broken — and the report that closed it
was the sharpest one: *"funciona em ShvIA e SShvTerm"*. Two other Tauri
applications updating on the same machine says the fault is not macOS, not the
feed, not the signature. It is ours.

`1.6.99` found the first half: `install()` asked for the barrier one microtask
after an IPC call whose release runs a macrotask later. True, and not enough —
because the screen that came back was `1.6.99`'s **own** new sentence, *"nothing
was installed, and nothing was attempted"*. The fix had made the window wider.
The window was never the problem.

**`beginSyncBarrier()` asked `pending === 0` and set `locked = true` in a single
instant, so it could not *become* true — it could only happen to be.** This
application polls the index every 500 ms, the knowledge panel every 3 s and the
device status every 15 s, and every one of those goes through `tracked()`. An
instantaneous attempt against that drumbeat is a coin toss, and installing an
update is the one caller that loses it in a way the user sees.

`acquireSyncBarrier()` does the two things in the order that works:

1. **Claim** — shut the door. `tracked()` refuses while claiming, exactly as it
   already did while locked, so nothing new gets in.
2. **Drain** — wait for the calls inside to leave. `pending` only falls from
   here, because step 1 stopped it rising. That is what makes the wait
   terminate instead of chasing a moving number.
3. **Hold** — and the door stays shut on the way out.

A timeout keeps a call that never settles reportable rather than hung on. `Y`,
not `Z`: this reverses how a documented core mechanism is acquired, and both
its callers change with it.

**The second caller matters as much.** *Apply received files* took the barrier
the same way, so the sync flow being set up right now carried the identical
defect, unreported only because nobody had got that far yet.

**And the refusals that remain now read as reasons.** `updater.rs` answers
`update_workspace_open`, `update_unavailable`, `update_unsupported` and
`update_busy` as bare tokens, and `1.6.69` printed whatever arrived verbatim.
Verbatim is right for the plugin's own errors — not ours to paraphrase — and
wrong for an identifier we wrote ourselves. Each gets its sentence, with the
token kept underneath, because that is still the string somebody pastes into a
report.

Six tests, and every one fails against the old instantaneous gate: the install
completes while a poller hammers `tracked()` on a 5 ms interval, the acquire
waits rather than refusing, the door shuts before the wait, a stuck call is
reported instead of hung on, composition still refuses, and the door reopens
afterwards.

## 1.6.102 - the sidebar came back with every folder shut

Reported from use: the application reopened on `FINANCEIRO-V1.md` — editor
loaded, tab strip right, caret restored — and the explorer showed `BLUE3`
collapsed and nothing selected. *"Sem foco no arquivo aberto."*

The word is *foco* and the missing thing is the **location**. The row draws
itself selected the moment it exists; it did not exist, because a directory is
listed only when it is first expanded and `restore()` expanded nothing. So the
one panel whose whole job is to say where a note lives was the only part of the
window that did not know.

`reveal(path)` opens each folder between the root and the note, listing a level
before expanding the next — because the child's listing is what proves the next
level is there. One `tree_list` per level, no content read. A folder that has
gone missing stops the walk instead of expanding a guess.

Called from `restore()`, and from `openPath` too: opening from the palette, a
search hit or the back/forward history is the same act as opening from the
tree, so the tree should end up in the same state either way.

The import this needs makes `tabs.ts` and `workspace.ts` mutually importing.
That is safe here and the comment says why — every use is `getState()` inside
an async action, so both modules have finished evaluating by the time one runs.
A top-level read would not be.

## 1.6.102 - the pairing form kept nothing, and answered somewhere else

Two reports in one sitting, from the panel that is hardest to fill in.

**It lost everything typed.** *"O app fechou e abriu e já perdi tudo que tinha
digitado."* Every field was plain component state, so it emptied on unmount —
and this is the one form in the application whose own instructions tell you to
close the workspace, next to a button that restarts the process. Six paths and
a server address, typed twice, and the second time under the impression that
the first attempt had done something wrong.

The draft is kept now, and survives a shape written by an older build: it is
spread over the blank request, so a field added since arrives empty rather than
`undefined`, which React reads as an uncontrolled input. **No secret is stored
— the credential's *path* is in the form; the credential itself is read by the
Rust side from that path and never enters the frontend.**

**And it answered in the wrong place.** *Reconnect existing queue* on a folder
that has never been paired put *"This storage does not support that."* at the
top of the panel, above the fieldset, three hundred pixels from the button that
caused it. A result that far from its cause does not read as a reply — it reads
as the panel having an opinion. This is the split placement named earlier in
the same session and left unfixed because the case that proved it had not
happened yet. It happened.

An action's result now sits beside the action, next to where the connection
test already answers. The panel's top line keeps the pause control's own
message, which is where that one belongs.

**The sentence is different too.** The core's `unsupported` is about storage,
and here the storage is fine: reconnect attaches to a queue that has *already*
been paired, and a fresh folder has nothing to attach to. Blaming the disk for
a button pressed in the wrong order, while the way out is the button
immediately to its left, is two failures. It now names that button.

## 1.6.101 - the sidebar moved every time you saved, and it was the index saying hello

Reported from use: *"quando vai salvar ele mexe na tela lateral"*, with a
proposal — half a second of delay. The instinct is right and the placement was
not, so this is the delay moved to where it does the work.

**What actually happens.** Saving makes the index stale. `IndexControls` polls
every 500 ms, sees `stale && !running` and starts a run. On four notes that run
is over almost immediately — but for one poll it is `running: true`, and that
flips two things at the bottom of the sidebar: the status sentence, and
*Rebuild index* into *Cancel*. `.index-controls` is a wrapping flex column in a
panel narrow enough that those sentences wrap at different line counts, so the
block changed height and the button moved under the pointer. Every save.

**A delay on saving would only have postponed it.** The run still starts, still
reports itself, still moves the button — half a second later, and with the
panel now lying about a state that has already changed. What the delay belongs
on is the *decision to mention a state that is about to stop being true*: a run
is announced only once it has lasted `ANNOUNCE_AFTER`, and the timer is cleared
when `running` goes back to `false`. A save that reindexes four notes now
changes nothing on screen at all; a real rebuild still says so, one beat later,
and its progress count still runs live.

Two things are fixed alongside it, because a timer that hides a symptom is not
the same as a layout that cannot produce it: the status line **reserves the two
lines its longest sentence takes**, and the button is sized for the wider of its
two labels. Either change alone would have left the other visible.

Three tests. **And the first version of the first one was worthless** — it
asserted after everything had settled, where the old behaviour and the new one
agree, so it passed with the fix reverted. It now asserts inside the window
between the `running: true` reading and the threshold, which is the only place
the defect was ever visible. With the hold removed, two of the three fail.

## 1.6.100 - the intermittent named its cause, which is what the queue was waiting for

The gate went red once on `receiver_restores_remote_moves_and_deletions_only_at_the_applied_path`
while this round was in it. No Rust was touched in either commit — the delivery
is TypeScript, JSON and Markdown — and it passed three times alone and on the
next full run, which is the familiar shape.

What is not familiar is that it **said why**. `1.6.10` made `ApplicationBlocked`
carry the cause it used to throw away, and the queue row closed on that with a
deliberate instruction: *the next step is not to investigate, it is to wait — at
the next occurrence the output names which call refused and why.* This is that
occurrence, and the output reads
`ApplicationBlocked { cause: "timed out waiting for the workspace write lock" }`.

**It names the lock**, which the same row says it is not. That claim was drawn
from the other two tests, whose `ApplicationBlocked` comes from
`notes_core::sync::capture` refusing on a re-read hash. Both are true and the
conclusion simply did not generalise: the variant has at least two paths and
they had been read as one. Two details worth keeping beside it — this is a third
test, not either of the two on the record, and the red run had no other session
compiling on the machine, unlike the earlier ones.

So the row stops saying there is nothing to chase. The next step is to split the
two paths by cause string, and then to find what holds the workspace write lock
long enough to time out in a tempdir with no external writer.

## 1.6.100 - two keys a text editor has, that this one did not

Both reported from use, in one sentence each, and both are the same shape: a key
pressed out of habit that did nothing, or did something alarming.

**`Tab` moved focus out of the editor.** `defaultKeymap` binds nothing to it, so
the browser's own behaviour stood and the key jumped to the next control — which
is what *"quando clico em tab ele pula de tela"* describes. And the question
underneath it deserves a straight answer: yes, indentation is meaningful in
Markdown. It is what nests a list item and what opens an indented code block. A
Markdown editor that cannot indent is missing a syntax, not a convenience.

CodeMirror leaves `Tab` unbound for a reason rather than by oversight: a `Tab`
that indents is a `Tab` that cannot leave, and an editor a keyboard user can
enter and not exit is a trap. So the cost is paid rather than ignored —
**`Escape` arms the next `Tab` to move focus instead**, the pattern CodeMirror's
own documentation recommends. The latch is per view and is spent by the `Tab`
that reads it, so the key goes straight back to indenting. `Escape` returns
`false`, so everything else bound to it still runs — the search panel closes as
it did.

**`Ctrl-Home` and `Ctrl-End` did nothing on macOS.** `standardKeymap` binds
`Mod-Home`, and `Mod` is `Cmd` there — so the document ends have always been
reachable by `Cmd-Home`, and the `Ctrl-Home` that every Windows and Linux user
has in their hands was unbound on the platform this is developed on. Both are
bound now, everywhere, shifted variants included: the cost of honouring a second
habit is one entry in a list, and the cost of refusing it is a key that silently
does nothing.

Six tests in `editor/keys.test.ts`, against a real `EditorView`. Proved
non-vacuous: collapsing the latch to `() => false` and dropping the `Ctrl-Home`
entry fails exactly the two that assert them.

## 1.6.99 - the update was refused by its own completed work

Reported twice, from two different versions, and the second report carried the
thing that identified it: *"Nothing was installed. If nothing asked for your
password, the application is running from somewhere it cannot replace itself."*
The application was in `/Applications`, owned by the user, with no quarantine
attribute, and `$TMPDIR` on the same volume — every condition that sentence
describes was false. And **the verbatim error `1.6.69` exists to print was not
there**, which is the whole tell: the plugin was never reached, so it had no
error to give.

The owner asked the question that closes it — *why does this work in two other
applications on the same machine and not here?* Because it was never macOS. It
was this:

`install()` closes the workspace first (ADR-074), the close is an IPC call, and
every IPC call goes through `tracked()`. `tracked()` gives its slot back inside
`setTimeout(…, 0)`, deliberately, so that the caller's own response continuation
is covered and not just the transport promise. But `await` resumes in a
**microtask** and that release runs in a **macrotask** — so `beginSyncBarrier()`
was called while `pending` still counted the close that had already finished. It
returned `false` every time a workspace was open. Nothing was downloaded,
nothing was extracted, nothing was renamed.

`settleSyncBarrier()` waits for the releases already scheduled. One
`setTimeout(…, 0)` is enough and is not a guess: timers with an equal delay fire
in the order they were queued. A call still genuinely in flight has scheduled
nothing yet and still holds the barrier shut, which is the refusal that means
something.

**And that refusal now says so.** It was setting `phase: "error"` with
`detail: null`, which rendered the platform advice for an installation that had
not started — the sentence above, about a `/Applications` the application was
already in. A `busy` phase carries its own: *nothing was installed, and nothing
was attempted*. The same button retries.

**The mock was why this was invisible.** `updater.test.ts` stubs
`beginSyncBarrier` to `() => true` and gives `leave()` a plain `async` body;
both are reasonable in isolation, and together they remove exactly the ordering
that breaks. The regression lives in `updater.barrier.test.ts`, where the
barrier is real and `leave()` goes through `tracked()` like the real one — three
tests, and deleting the fix fails the first.

## 1.6.98 - a note inside a folder read as a third sibling of the folder

Reported from use, and the report is the measurement: with `BLUE3` expanded over
`FINANCEIRO-V1.md`, the owner said *"I thought the file was below, in the BLUE3
folder"* — while looking at a screen where it already was. The tree had nested
it correctly and failed to say so.

**Indentation alone does not answer *inside what*.** A child sat 14px in, and
directly beneath it came a sibling of its parent at 0px. Three rows, three
different meanings, and the only thing separating them was an offset roughly the
width of one character — which the eye reads as alignment noise, not as
containment. Depth was in the DOM and nowhere a reader could see it.

Two additions, both of them things the tree had the information for and never
drew:

- **One indent guide per ancestor**, landing on each one's chevron column, so a
  row four levels down can be traced back to the folder holding it instead of
  being measured against the row above. Drawn on the row rather than as a border
  on the nested list, because the hover and selection washes have to keep
  spanning the whole sidebar — an inset highlight is how a deep row stops
  looking like it can be clicked. That forced `background` to become
  `background-color` in both wash rules: the shorthand resets `background-image`
  and takes the guides with it.
- **A disclosure chevron.** `Folder` against `FolderOpen` reports the state you
  are already in; it never says a collapsed folder has anything in it, which is
  the one thing you want before clicking. A file gets the same box left empty,
  so every name still starts in one column.

The depth reaches CSS as `--depth`, a number rather than a colour, so it is not
the kind of inline value `tools/check.sh` refuses.

Two tests, proved non-vacuous: removing the chevron and removing `--depth` makes
exactly those two fail and leaves the three older ones green.

**What this is not.** The reference was FrankMD's explorer, which also drops the
`.md` from every row. That one is a product decision with a sketch in
`product.md` to match, and it is not smuggled in here.

## 1.6.97 - the round stops because the methods ran out, not the willingness

`.loop/STATUS.md` records why a round ended, and this one ended for a reason
worth writing precisely: four methods were applied to exhaustion and what is left
needs a command I cannot give.

**Sweeping a document against another document** — every page measured against
what shipped after it, and against every other page making the same claim.
**Executing a documented path instead of reading it** — six of them; the clean
clone, the MCP configuration, the sync preview, the operator CLI, the audit, and
the permission filter over the remote transport. **Asking whether a named
mechanism exists in the code** — all thirteen documents. **Watching a CI run
because my own change might break it** — which is what surfaced forty-seven red
runs that predated me.

What remains is three owner acts, each already written down with its mechanism:
`gcc-mingw-w64-x86-64`, which now blocks five pieces of work; SVM in the
firmware, which is the whole of `R4g`; and three product questions about
retention, mobile lifecycle and device acceptance, in `.continue/0.6-sync.md` as
a gap rather than a guess.

The `loop-work` skill is explicit that fabricating an item to keep a round alive
is the worst available outcome, and it is right: a queue item invented to avoid
stopping is indistinguishable, later, from one somebody needed. So the round
stops with the block written instead.

`1.6.31` to `1.6.97`: sixty-seven versions, the gate green before every push,
271 versions with Releases, CI green, and a gate that went from 26 steps to 33
and now measures itself.

## 1.6.96 - the acceptance documents and the decision record, checked the same way

The identifier check that found three absences in `ARCHITECTURE.md`, turned on
the two document sets that had not had it: the nine `ACCEPTANCE-*.md` pages and
`decisions.md`.

**The acceptance set is clean.** Every test file and every test function they
cite as evidence exists — `Menu.test.tsx`, `switch.rs`, `markdown-actions.test.ts`,
`::a_symlink_at_the_temp_path_never_receives_the_write` and the rest. That is the
layer the whole acceptance system rests on: a document citing a test that is not
there is evidence that is not there, and there is none of it.

**The decision record has two references and both are ADR vocabulary.**
ADR-005's `file_id` and `content_hash` are already annotated — ADR-020 amends
exactly that wording and was written for it. ADR-004 names `workspace.json` among
what `.notes/` holds, and no such file ever shipped: it is `registry.json`,
`session.json`, `settings.json`, `recent.json` and `index.db`.

A dated note says so, and the original sentence stays — the same treatment as
`1.6.48` and `1.6.88`, because an ADR records what was decided on the day and one
that edits its own words stops being a record. The decision there is the rule and
not the list: *delete the directory — does the user lose something they wrote?*
That rule is unchanged and is what `.notes/` is still tested against.

Every document in the repository has now been checked this way. One had three
absences, one has an illustrative name, and the remaining eleven are exact.

## 1.6.95 - the same question asked of every other contract, and they are clean

`ARCHITECTURE.md` named three mechanisms that do not exist (`1.6.93`, `1.6.94`).
The obvious next question is whether that is a habit or an outlier, so every
identifier in the other five contract documents was checked against the source
the same way.

| Document | Named | Absent |
|---|---|---|
| `SYNC-0.6.md` | 19 | **0** |
| `KNOWLEDGE-0.3.md` | 14 | **0** |
| `MCP-0.7.md` | 12 | **0** |
| `SERVER-0.5.md` | 8 | 1 — `mod_proxy`, which is Apache's |
| `SCOPE.md` | 24 | 3 — `LSSupportsOpeningDocumentsInPlace`, `UIFileSharingEnabled`, `ScopedFileSystem`, all iOS and all behind `[0.4]` |

So it is an outlier, and the reason is legible: `ARCHITECTURE.md` is the oldest of
them and the one written furthest ahead of the code — a design document that was
never re-read as an implementation description after the implementation arrived.
The others were written next to the work they describe.

Recorded in that document's header, so the next reader knows §11 in particular is
a design before they build against it, and knows the rest of the contract set was
checked rather than assumed.

A sweep that comes back clean is evidence, and five of six is the most reassuring
result this method has produced.

## 1.6.94 - two more mechanisms the architecture names and the code does not have

`1.6.93` found the capability matrix describing detection nobody wrote. The same
question asked of the whole document — does each named identifier exist? —
returns eighty-one candidates and seventeen absences, most of them fine: status
words, GitHub Actions keys, iOS APIs behind `[0.4]`, and the `statfs` family just
corrected. Two are not fine.

**`note_convert_encoding` does not exist**, and the page said the editor stays
disabled *"until the user runs `note_convert_eol(…)` or `note_convert_encoding`
explicitly"*. The first command is real, in `commands.rs`, `lib.rs` and
`ipc/index.ts`, with `Convert to LF` and `Convert to CRLF` in the interface. The
second is nowhere.

So the document promised a way out of the invalid-UTF-8 read-only state that the
product deliberately withholds — and **the product is right**. The string it
shows reads *"nothing will be converted without your say-so"*, which is honest
about there being no conversion. Re-encoding a file is a guess about what those
bytes were, and a guess that rewrites the user's bytes is what
[ADR-001](docs/decisions.md#adr-001--markdown-files-on-the-filesystem-are-the-source-of-truth)
forbids. The page now says that, and that adding one would need an ADR rather
than a function.

**`FsEvent` does not exist either.** The crate table credited `notes-fs` with a
*"`notify` watcher normalized to `FsEvent`"* and the pipeline diagram named its
variants. What `watch.rs` exposes is `Watch` and `Degraded`. The table now names
those, and the diagram says the normalized shape below it is the design.

Neither is a bug in the code. Both are the same defect as §11: a specification
written in the present tense, in the document `CLAUDE.md` sends people to before
they change structure — where the cost is somebody building against a type that
is not there.

## 1.6.93 - the capability matrix describes detection that does not exist

`ARCHITECTURE.md` §11 opens *"The adapter reports `Caps` per root; the core
adapts behaviour"* and closes by naming the detection: `statfs().f_type` on
Linux, `pathconf` + `statfs` on macOS, `GetVolumeInformationW` on Windows,
cached in `registry.db`.

**None of those four calls appears anywhere in the repository.** `LocalFs`
answers `Caps::LOCAL`, a compile-time constant in `notes-model` keyed on the
target OS: `trash` off on iOS and Android, `native_id` behind unix-or-windows,
`preserve_mode` behind unix, everything else `true` everywhere. The filesystem
under the workspace is never asked.

So no row in that table can fire. A workspace on exFAT reports `trash: true`; one
on an SMB mount reports `atomic_replace: true`. And the non-atomic-backend banner
of `1.6.17`, which reads `info.caps.atomic_replace`, stays invisible not because
local filesystems are atomic — they are — but because **nothing in the system can
answer otherwise**.

This matters because §11 reads as a description of runtime behaviour in the
document `CLAUDE.md` names as the one to read before changing structure. The
section now opens by saying it is a specification, and the detection paragraph
says *when it is built*.

**`ACCEPTANCE-0.1a.md` had the softer version of this** and I sharpened the wrong
half at `1.6.64`: it said those rows are *"asserted rather than observed"*, which
reads as untested. Unimplemented is a different claim and the one that is true.
Corrected there too.

**What is actually queued is the cheaper half**, and worth separating: the Android
SAF tree of `MOBILE-0.4.md` must answer `atomic_replace: false`, and it will do
that by being a different `FileSystem` implementation — not by detecting a
filesystem. Per-root detection for exFAT, SMB and NFS is queued nowhere, and the
section now says so rather than leaving a reader to assume it is coming.

## 1.6.92 - a third Windows-only intermittent, and the three are one finding

CI went red on `an_index_that_is_still_building_is_not_restarted_by_a_change`
(`deep.rs:599`) and green on the next run of the same content. The assertion is
that the index **finishes** while the workspace keeps changing; on the runner it
was still `building: true` at 4,869 indexed after 4,361 changes.

That is the third test that fails only on Windows, and the three have one shape:
each assumes a unit of work fits inside a window that runner does not guarantee.
`rate_limit_bounds_authenticated_requests` needs sixty-one requests inside one
fixed minute. `received_bytes_remain_pending_until_explicit_application` counts
peer log lines. This one needs a walk to complete while changes arrive.

**So the queue now carries it as one finding rather than three rows of bad luck**,
because the repair is the same movement in all three: stop measuring elapsed time
and measure the event — wait for the state the test is about instead of assuming
the window was long enough to reach it. Three separate "flaky test" items invite
three separate loosened assertions, which removes the evidence along with the
red.

None of them can be fixed here: all three touch Rust, and `clippy (windows)`
cannot run on this machine. That is the fifth piece of work behind the same
missing package.

## 1.6.91 - the new checker was right locally and wrong in CI, for the reason it exists

`1.6.90` added `tools/changelog-versions.py` and CI answered with **264 false
failures**: every heading but the newest reported as never committed.

`actions/checkout` is shallow by default. The check asks `git log -p --
version.md` whether some commit ever carried each version, and on a one-commit
checkout the answer is no for all of them. The check was correct; the ground it
stood on was not there.

Two changes, and both matter.

**The `contracts` job now checks out with `fetch-depth: 0`**, and only that job —
it is the one that reads history, and the others have no reason to pay for it.

**And the shallow case is detected rather than mis-answered.** A check that
cannot run must say so instead of producing a confident wrong answer; that is
the same rule `tools/check.sh` applies with `FAILED, not run — <reason>`, and it
is the difference between a check that was skipped and a check that passed, which
`1.6.18` already paid to learn. `git rev-parse --is-shallow-repository` is one
call, and the message names both remedies: `fetch-depth: 0` in CI,
`git fetch --unshallow` locally. Verified against a real `--depth 1` clone.

**Caught by watching the run, which is the third time today.** `1.6.51` put a
step in a job and watching it surfaced 47 red runs nobody had looked at;
`1.6.53` fixed what that exposed; this one is my own check failing for a reason
that only exists in CI. A gate that is green on one machine is a claim about that
machine.

## 1.6.90 - the gate now notices a version that was written and never committed

`1.6.89` folded away a `CHANGELOG.md` heading for `1.6.87`, a version that had an
entry, a `version.md` bump and a green gate, and no commit. Nothing could have
caught it: `release.sh` walks `version.md` across history and never saw that
number, and `pre-push` compares against the remote where the following bump was a
legitimate increment.

`tools/changelog-versions.py` catches it: every `## X.Y.Z` heading must be a
version some commit actually carried, **except the one `version.md` currently
names**, which is the commit being written and has not been made yet.

**Its first draft asked the tags, and the first run failed on the version it had
just shipped.** A tag is created by the release workflow *after* the push, so a
gate run in the minutes between is red for a version that is perfectly fine — and
fetching tags would put the network inside a check that has to work offline, which
is the reasoning `doc-links.py` already carries about not resolving external
links. `git log -p -- version.md` is local, is one call, and is the same source of
truth `release.sh` walks. A version is real if that file ever held it.

Today: 265 headings, 264 carried by a commit, `1.6.90` in flight. Proved
non-vacuous against the real failure — reinserting the orphaned `1.6.87` heading
fails by version number and says which way to fix it: fold the entry into the
version that shipped the work, or, if the work really did ship under that number,
the commit is what is missing rather than the entry.

Seventh checker, and the first of them that guards the release mechanism rather
than the documentation. In the gate and in CI, which `ci-parity.py` would have
insisted on anyway.

## 1.6.89 - a version existed as a heading, in no commit, and could never have a Release

`1.6.87` had a `CHANGELOG.md` entry, a `version.md` bump and a green gate, and
was never committed: the next bump overwrote it, and its work went out inside
`1.6.88`. So the file carried a `##` heading for a version that appears in no
commit, and `./tools/release.sh --backfill --dry-run` does not list it at all —
it walks `version.md` across history, and `version.md` never held `1.6.87`
anywhere.

**That breaks the invariant the whole release mechanism rests on**, stated in
`versioning.md` and in `CLAUDE.md`: the `version.md` on GitHub equals the
Releases on GitHub, and each `##` heading *is* a commit subject. A heading whose
commit does not exist is a version somebody will look for in `git log`, in the
tags, and on the Releases page, and not find in any of the three.

The orphaned entry is folded into `1.6.88`, under a subheading that says what
happened, rather than deleted — the work it describes is real and shipped. And
rather than left in place, because *"this file is never rewritten"* protects
published history; `1.6.87` was never published, which is the entire defect.

**The mistake was mine and mechanical:** bump, write, gate, and then start the
next item without committing. The pre-push hook cannot catch it — it compares
`version.md` against the remote and `1.6.88` was a legitimate increment from
`1.6.86`. Nothing in the gate looks for a changelog heading with no commit
behind it, which is now a thing worth knowing about the gate.

## 1.6.88 - a fourth copy, inside an ADR, corrected by appending rather than editing

Sweeping the whole repository for the `WEBKIT_DISABLE_DMABUF_RENDERER` claim
after `1.6.87` — which was itself the sweep I should have done at `1.6.86` —
found one more, inside **ADR-033**: *"the owner's shell already exported"* it, as
the explanation for why a misdiagnosis survived so long.

Handled differently from the other three, on purpose. `SPIKE-0.0.md` and
`DECISIONS-0.1b.md` are pages describing how things are, so they were corrected
in place. An ADR is a record of what was decided **and believed** on a particular
day, and one that quietly edits its own reasoning stops being a record — the same
call as `1.6.48`, which left ADR-037 saying *twenty-five* because twenty-five was
what was decided that day.

So the sentence stays and a dated correction sits under it, carrying the part
that changes for the next reader. The hazard ADR-033 records is untouched and the
decision is untouched; what moves is the remedy. It is not *"clear your shell
profile"* — nothing in any shell file sets this. It is that **a run from a
terminal inside that application and a run from the desktop session are different
tests**, and only the second exercises the workaround unaided.

Four copies of one claim, found across three sweeps, in a repository where the
rule about exactly this is written down and was written down by me. The sweep is
cheap; remembering to run it is the part that is not.

### Folded in: what was written as `1.6.87` and never committed

The two `DECISIONS-0.1b.md` corrections shipped inside this commit. They had
their own changelog entry and their own `version.md` bump, and then the bump was
overwritten by this one before either was committed — so `1.6.87` existed as a
heading, in no commit, and `release.sh` could never have given it a Release.
Folded here rather than left orphaned, because a version in this file with no
Release breaks the one invariant the release mechanism rests on.

`1.6.86` traced `WEBKIT_DISABLE_DMABUF_RENDERER` to `sshvterm-sidecar` and
corrected `SPIKE-0.0.md`, which said the owner's **shell** exported it. Then I
did not sweep for the claim.

`DECISIONS-0.1b.md` carried it twice — *"already exported in the owner's shell"*
at the entry explaining a false premise, and *"the owner's environment already
exports"* in the note that invalidates milestone 0.0's first criterion.

**This is exactly the rule `1.6.60` was written to record**, four hours and
twenty-six versions ago: *a fact that appears in one document appears in three,
and correcting the instance in front of you leaves the others saying the old
thing with the same authority.* Writing it down did not make me do it.

Both corrected, and the correction earns its space in the second one: the
variable follows **how the application was launched**, not who launched it, which
is the difference between "the owner's machine is contaminated" and "runs from a
terminal and runs from the desktop session are different tests". The first reads
as an excuse; the second is a procedure.

## 1.6.86 - the variable that makes the spike's first criterion unanswerable is not in any shell file

`SPIKE-0.0.md` warns that a run with `WEBKIT_DISABLE_DMABUF_RENDERER` already set
proves nothing about criterion 1 — `linux.rs` refuses to override a value the
user set, and logs that it did. The warning said *the owner's shell* exports it
and told the tester to unset it.

Traced rather than repeated. It is in **none** of `~/.bashrc`, `~/.profile`,
`~/.zshrc`, `/etc/environment`, `~/.config/environment.d/` or the systemd user
environment. Walking `/proc/<pid>/environ` up the process tree finds it entering
at `sshvterm-sidecar`, absent in `sshvterm` itself and absent in `gnome-shell`.

**That changes the instruction from a chore into a distinction.** A process
started from a terminal inside that application inherits the variable; one
started from the desktop session does not. The two ways of launching the
application are therefore not the same test, and only one of them answers
criterion 1 without intervention — which is also the shape of every "works from
the launcher, not from the terminal" report anybody will ever file about this.

The note now carries the one-line check that settles it before a run rather than
after, and says where the variable actually comes from, so somebody who unsets it
in their shell and sees it return knows why.

No judgement about `sshvterm` exporting it: that is the owner's own application
and may well be doing the right thing for itself. What matters here is that the
spike's environment was being described from memory.

## 1.6.85 - the round's closing record, and what is left is three commands

`.loop/STATUS.md` carries how a round ended, and rounds 5 and 6 ran long enough
that the summary is worth writing down rather than leaving in a chat nobody
re-reads: `1.6.31` to `1.6.84`, fifty-four versions, the gate green before every
push, 260 versions with Releases and CI green.

Two method changes are the part worth keeping. **Sweeping instead of reading** —
after correcting the same macOS claim three times, because a fact that lives in
one document lives in three and fixing the instance in front of you leaves the
others saying the old thing with equal authority. And **executing documented
paths instead of reading them** — six of them, two defects found, four
confirmations, the last of which confirmed a correction of mine rather than a
claim of the project's, which is the case where being wrong would have cost most.

What is left needs the owner, and it is three things: `gcc-mingw-w64-x86-64`,
which has now blocked four pieces of work; SVM in the firmware, which is the
whole of `R4g`; and three product questions about retention, mobile lifecycle and
device acceptance, which are written into `.continue/0.6-sync.md` as a gap rather
than guessed at.

## 1.6.84 - the permission correction, confirmed by asking the server instead of the source

`1.6.80` corrected three documents — including `security.md`, the one that wins a
conflict — after reading `AgentService::permission` and finding that eight tools
map onto six permissions. A correction derived from reading is a hypothesis with
good evidence; this is the same claim asked of a running server.

Two credentials, one permission each, `tools/list` over `POST /v1/mcp`:

- `read` alone returns **`notes_list` and `notes_read`**
- `update` alone returns **`notes_append` and `notes_update`**

Which is exactly what the corrected pages now say, and it is worth having done
because the alternative was leaving a normative document standing on a source
reading. Recorded in `ACCEPTANCE-0.7.md` beside the suite's own coverage, with
what it costs an operator to know: a credential that may read a note may also
list the subtree, and one that may edit may also append — neither separable, and
a least-privilege design that assumed otherwise was designing against a sentence
rather than against the server.

Sixth documented path executed. The score is two defects found, four confirmations
— and this one confirmed a correction rather than a claim, which is the case where
being wrong would have been most expensive.

## 1.6.83 - the audit was grepped for the three things it promises never to hold

Fifth documented path executed. `SERVER-0.5.md` §*Audit and storage* promises the
audit never records `Authorization`, note text, query text or plaintext tokens,
and that a client's `X-Request-Id` correlates to it. Those are security claims,
and nothing had checked them from outside the code.

Server started, a note created through the documented `POST` with
`If-None-Match: *`, a read, a search — with **three distinct markers planted in
three places**: one inside the note's text, one in its path, one in the search
query. Then the audit was grepped for all three, for the credential secret, and
for the word `Authorization`. **All five: zero.**

What the audit does hold is exactly the page's list — credential UUID, an
allowlisted operation, peer, request UUID, result, a short target hash, time. And
the `X-Request-Id` returned to the client appears in it, which is the half that
makes a support question answerable without asking the user what they were
editing.

Three refusals fell out of the same session, each one a documented claim: `PUT`
without `If-Match` is **428 `if_match_required`**, no credential is **401**, and
the listener is on `127.0.0.1:8787` and nowhere else — `ss -ltn` rather than
trust.

Recorded in `ACCEPTANCE-0.5.md` beside the CLI check, and the owner's audit step
**stays**: a machine confirming three markers are absent is not a person reading
a real session's audit and recognising that nothing in it describes their notes.
The check narrows what their walk has to be suspicious about; it does not replace
the suspicion.

## 1.6.82 - the operator CLI does what its page says, refusals included

Fourth documented path executed rather than read. `SERVER-0.5.md` §*Local
operation* is the first thing an operator runs, and the first step of the 0.5
owner walk sits on top of it.

Run verbatim against a throwaway data directory, every claim holds:
`workspace create` → `token create` → `serve` needs nothing the page omits;
`token create` prints only the credential UUID; the secret file lands at `0600`
and a second create onto the same filename is refused with `File exists (os error
17)`; `token list` is redacted; `-` grants `[]`; a workspace name with capitals
and a space is refused.

**The part worth checking deliberately was the exit codes.** Four refusals —
reused filename, invalid name, unknown workspace, unknown subcommand — all exit
`1`. That is not a formality here:
[ADR-084](docs/decisions.md#adr-084--a-step-that-publishes-installs-or-deletes-is-verified-by-reading-back-what-it-changed)
was written today because a release step returned zero while publishing nothing,
and a refusal that exits zero is the same defect one layer down — an operator's
script would file a credential that was never created.

Recorded in `ACCEPTANCE-0.5.md` as a dated machine check beside the 0.6 one, and
in the same shape: explicitly not a ticked box, and explicitly narrow. It says
the commands behave as documented. It does not say a deployment serves notes over
TLS to the owner's devices, which is the walk.

Four paths executed now — clean clone, MCP configuration, sync preview, operator
CLI. Two found defects, two came back clean.

## 1.6.81 - the sync preview keeps every promise its page makes, checked by running it

Same method as `1.6.79` and `1.6.80`: run the documented path instead of reading
it. This time it came back clean, and that is worth recording rather than
discarding — a verification that finds nothing is evidence, and this one converts
four asserted claims into observed ones.

`SYNC-0.6.md` §*Run the preview* promises four things about `notes-sync-plan`.
Run against two real folders — one note identical on both sides, one with the
same path and different bytes, one only on the left:

- the three actions mean what the mode table says: `link`, `conflict`, `upload`,
  each on the pair it should be on;
- the output carries paths, identities and hashes and **never note text** — both
  bodies held planted markers and neither appears anywhere in the JSON;
- nothing is created inside the source folders, before or after;
- a repeated preview against the same state directory returns **identical note
  UUIDs**, which is the claim the whole pairing rests on.

Recorded in `ACCEPTANCE-0.6.md` as a dated machine check under the automated
section, explicitly **not** as a ticked box — the rule that a walk is the owner's
does not bend because a machine agreed with the page. What it buys them is a
starting point: the walk can begin at the pairing step instead of re-checking the
command underneath it.

Three documented paths have now been executed rather than read — the clean clone,
the MCP configuration, this. Two found defects and one did not, which is about
the ratio that makes the method worth continuing.

## 1.6.80 - eight tools, six permissions, and three documents said otherwise

Ran the MCP configuration exactly as `KNOWLEDGE-0.3.md` prints it — the same
JSON, a real workspace, the release binary, `initialize` then `tools/list`. The
example works verbatim, which is the first thing worth knowing about a
configuration page.

What came back does not match what the contracts say. Five permissions
(`read, search, create, update, move`) returned **seven** tools.

`AgentService::permission` maps `notes_list | notes_read` to `Read` and
`notes_update | notes_append` to `Update`. **Eight tools, six permissions.**
`MCP-0.7.md` said *"each behind its own permission"*, `roadmap.md` §0.7 said
*"eight, each behind its own permission"*, and `security.md` — the normative one,
in the row I added at `1.6.34` — said it twice.

**This is not pedantry about a count.** Somebody writing a least-privilege
credential from those sentences believes they can grant reading a note without
granting a listing of the subtree, or grant editing without granting append. They
cannot, and the page they would check says they can. That is the shape of a
documentation defect that becomes a security one: it does not make the code
wrong, it makes the operator's model of the code wrong.

Corrected in all three, each naming which pairs share and what that grants.
`security.md` gets the sharpest wording because it is the page that wins a
conflict.

**Found by running the documented path rather than reading it**, which is the
same method that produced `1.6.79` an hour earlier — and both findings were in
the half of the document nobody re-reads, because it looked settled.

## 1.6.79 - the onboarding section told a contributor to copy a file that does not exist

`docs/runbook.md` §2 is *From a clean machine to running*, and it was still the
skeleton's:

```
# install, configure, run — fill this in
cp .env.example .env
```

`.env.example` does not exist and never has — `git ls-files` matches no `.env`
anything — because this application has no configuration to copy. Below it sat an
italic note asking the author to say which path this is, Docker or the whole
chain, which is a question to the writer left where the reader stands. Same shape
as `SECURITY.md`'s supported-versions before `1.6.40`, on the page somebody opens
when they have nothing working yet.

Rewritten from a measurement rather than from memory: cloned into an empty
directory and run, twice.

**A Rust toolchain alone gets 37 of 39 steps.** The two failures are the frontend
pair, and they fail *by name* — `FAILED, not run — no node_modules in this
checkout` — which is `1.6.18`'s guard behaving exactly as designed, in the
situation it was written for. `npm ci` in `apps/notes-app` is the entire remedy,
after which the gate is **green in 41 seconds across 35 steps**, `cargo test`
being 19 of them.

Three details the old text could not have had. `cargo-audit` and the
`x86_64-pc-windows-gnu` target install themselves on first use; **the MinGW C
compiler deliberately does not**, because a check script should not put a C
toolchain on somebody's machine unasked — so that step fails naming the package,
with a declared opt-out. And there is no Docker path for the application, which
is worth saying rather than leaving as a gap: `server/compose.yml` is the 0.5
server, a separate process on the owner's own host.

## 1.6.78 - an acceptance row asked the owner to confirm a feature that shipped

Measuring the catalogue the other way round — not *does every `t()` resolve*,
which `tools/i18n-keys.py` has checked since `1.1.31`, but *does every string
reach a screen* — found six that do not. Five are the old top-bar view controls,
`Source`/`Preview`/`Split`, replaced at 0.1d by the note header's toggle
(`ACCEPTANCE-0.1d.md` §3 records that move as `U9`). The sixth is worse than
dead.

`rail.graphSoon` reads **"Graph view arrives at 0.3, with backlinks"**. 0.3
shipped. `Rail.tsx` renders Graph as an ordinary enabled panel with no tooltip,
and the string has no caller at all.

**And `ACCEPTANCE-0.1d.md`'s I1 still told the owner to verify that "Graph is
visibly disabled and its tooltip says 0.3".** That is a row they can only fail:
walk it today and the feature works, which reads as a defect against the
document rather than as the document being three milestones behind.

The row now says Graph shows its panel like the other two, and says what it used
to say and why it changed — a corrected expectation that hides its own history
invites the next reader to wonder whether the walk was ever right.

Both catalogues lose the six, so a translator stops maintaining text nobody
shows. `i18n-keys.py` is green either way, because its direction is the other
one; the 133 frontend tests and `tsc` confirm nothing referenced them.

**No new checker for this.** Reaching a key through `t(\`prefix.${…}\`)` or
through a variable is normal here — `Toolbar.tsx` holds its six labels in an
array — so the measurement needs prefix reasoning and a literal scan, and gets
false positives from both. Six findings in 349 keys is a sweep worth repeating by
hand, not a gate step worth trusting.

## 1.6.77 - the two decisions taken without the owner are in the file that exists for them

`.loop/ASSUMPTIONS.md` is the ledger of what an agent decided while nobody was
watching — the `loop-work` skill calls reviewing it *the price of not having been
interrupted*. Two of today's decisions belonged in it and were only in the
changelog, which records what happened rather than what was chosen.

**Promoting `product.md` from `PROPOSED` to `ACTIVE`** (`1.6.47`). Justified by
the page's own rule and by the specification having left `.continue/` when the
work was produced — but changing a governance document's status is a decision,
because golden rule 2 makes the status decide who wins a contradiction. The entry
records the alternative that was rejected and why waiting had a cost of its own:
leaving it `PROPOSED` keeps the page `CLAUDE.md` names as required reading in the
position of the one that gives way.

**Normalizing twenty-six ADR statuses** (`1.6.49`). Editing the decision record is
different from editing a document, and the entry says what was and was not
touched: the word changed, no decision changed, and no ADR text outside the
status line was altered.

Both carry how to undo them, which is the part of that file that makes it a
ledger rather than a diary.

Neither was hidden — both have full reasoning in `CHANGELOG.md`. But the
changelog is read forwards by somebody asking what happened, and
`ASSUMPTIONS.md` is read by somebody asking *what did it decide for me*. A
decision that is only in the first is findable by someone who already suspects
it exists.

## 1.6.76 - the gate grew 23% in a day and nothing could say what that cost

`tools/build-clock.sh` measures the build, end to end and step by step, and its
own header says why: *"which phase should I optimise"* and *"is this machine
slower than the other one"* were questions only one platform could answer until
something measured them. The gate had the same blind spot and a fresher reason —
it went from 26 steps to 32 today, and the only honest answer to what that cost
was a shrug.

It measures itself now, and the first reading is the point of having it:
**38 seconds for 35 steps, of which `cargo test` is 17.** Twenty-four steps come
in under a second and are summed into one line rather than listed, because thirty
names at `0s` bury the three that matter. The six checkers added today are all in
that sum.

So the gate is not the thing to optimise, and now that is a measurement rather
than an impression — which matters because `CLAUDE.md` is explicit that a control
which costs too much gets bypassed: *a push that waits four minutes becomes
`--no-verify` the following week, and then the control is dead.*

**It is not `source tools/build-clock.sh`, and that is deliberate.** The two
`step` functions have opposite contracts: the build's aborts on the first
failure, because a bundle built from a failed compile is worse than no bundle;
this one keeps going and reports every failure, because the answer to *what else
is broken* should not cost another run. A shared helper would have to serve both,
and the difference is the whole point of each.

**And the parity checker caught itself on the comment saying so.**
`ci-parity.py` read every `tools/…` path in `check.sh`, including the one inside
that explanation, and demanded a workflow for a file the gate never executes. It
now drops comment lines first — a correctness fix, not tidiness: it claims to
list the scripts the gate *runs*, and a guard that needs an exemption for its own
imprecision has stopped measuring what it says it measures. Re-proved both ways.

## 1.6.75 - a range that claims every row now has to be able to count them

`1.6.74` added one acceptance row and edited four files to say so — the queue
item, two documents' pointers and the index — none of which contain the row. That
is the shape that goes wrong: the file nobody edits is the one that quietly
undercounts.

It has gone wrong. At `1.6.41` the queue told the owner to walk `I1–I10` where
there were sixteen, and **undercounting is the expensive direction**: the walk
stops at ten, the item is ticked, and the six rows added since are never walked
by anybody, while the page they live on still says they are pending.

`tools/doc-ranges.py` reads the highest `| X<n> |` row out of `docs/` and fails
the gate when a cited `X1–X<n>` disagrees. Ten such ranges exist today across six
files, and they agree: C=15, I=16, K=15, M=12, U=12, V=6, X=13.

**Only ranges starting at 1 are checked**, and that boundary is the whole design.
`I11–I13` is a deliberate reference to three rows that need no phone; it is not a
claim about how many rows exist, and a checker that treated it as one would need
an exemption list longer than its findings. A range that starts at 1 *is* that
claim, which is what makes it both checkable and worth checking.

Proved against the real mistake rather than an invented one: setting the queue
back to `I1–I10` fails with that file, that line, and the number it should have
said.

**And it failed on its own history first.** The `.loop/` note describing this
change quotes the old wrong range, and the checker read the quotation as a claim.
`CHANGELOG.md` and `.loop/` are excluded for that one reason: a record of a
corrected mistake has to be able to contain the mistake. Forbidding a wrong
number in the files whose job is to remember wrong numbers is a check that fails
on the truth.

Fourth checker in the gate today, and it runs in CI too — `ci-parity.py` would
have failed if it did not.

## 1.6.74 - the update that fails is now a walk, because it stopped being a dead end

`C14` walks the update that works. Nothing walked the one that does not — which
is the flow that was reported from use, and the one that has changed four times
today: it now keeps the cause, prints it verbatim, and picks its advice by
platform.

`C15` is that walk, in `ACCEPTANCE-0.1c.md` where the criterion lives and in
`ACCEPTANCE-0.1d.md` §3 where it is actually performed. It is provokable rather
than hypothetical: run from the mounted `.dmg` on macOS, or dismiss the password
prompt on Linux.

Three things have to hold, and the first is the oldest. **The workspace you were
sent back to is the one you had** — the install closes it through the normal
flow, so a failure after that point must not strand you at Welcome, which
`install()` has handled since `1.3.7` and nobody has ever watched. **The sentence
names this platform's cause**, which `1.6.72` fixed after `1.6.69` gave everybody
macOS's advice. **The error is printed underneath, verbatim**, which is the line
somebody pastes into a report.

The counts that name these rows move with them: `0.1c`'s pointer, `0.1d`'s
heading and range, `docs/README.md`, and the queue item that tells the owner
which flows to walk. That is four places for one row, which is the argument for
having swept them at `1.6.61` rather than finding them one at a time now.

## 1.6.73 - three tests for the branch that was wrong for one commit

`1.6.72` made the failure hint follow the platform and shipped it with no test of
the branch — the frontend suite went green because nothing asserted which
sentence appears where.

Three do now: macOS gets the translocation advice, Linux gets the password one
and **must not** get the macOS one, and an unreachable `env_report` falls back to
the neutral sentence while still showing the error. Proved non-vacuous against
`1.6.69`'s behaviour — pinning the key to the macOS string makes two of the three
fail, and undoing it makes all six pass.

They assert the branch rather than the wording: one `waitFor` on a fragment of
each sentence, and an explicit `queryByText(...).toBeNull()` on the *wrong*
advice, which is the assertion that actually protects a Linux user. A test that
only checks the right string appears passes just as happily when both do.

## 1.6.72 - the advice I shipped an hour ago is wrong on the platform this is built on

`1.6.69` replaced *"check your connection"* with *"the application is probably
running from somewhere it cannot replace itself — move it to Applications"*. That
is the right advice on macOS and meaningless on Linux, where there is no
Applications folder and the failure is a password prompt that never appeared.

One sentence cannot serve both, so it stopped trying. `env_report` already
answers which platform this is — `std::env::consts::OS` — and the banner already
calls it for the running version, so the hint now follows the platform with no
new Rust:

- **macOS** keeps the translocation advice, which is the common cause there.
- **Linux** says installing a package needs a password, and that no prompt
  appearing means this session has no way to ask — which is the `pkexec` /
  `zenity` / terminal-`sudo` chain giving up.
- **Anything else, or an unreachable report**, gets a neutral *"nothing was
  installed, the error is below"*.

The verbatim error shows in all three, which is the part that does not depend on
guessing the platform right.

**Worth naming rather than quietly fixing:** the message shipped at `1.6.69` was
written while diagnosing a macOS problem, and it generalised a macOS remedy to
everybody. It was still an improvement — it stopped blaming the connection — and
it was wrong on the machine it was written on, which is the kind of wrong that
survives review because the author never sees it.

## 1.6.71 - the troubleshooting section aged one commit after it was written

`1.6.67` wrote *When "the update could not be completed"* around a single
question — *did macOS ask for your password?* — because at that moment the
application showed one generic sentence and nothing else, so the user had to
infer the cause from behaviour.

`1.6.69`, one commit later, made it print the actual error. The section did not
say so, which left it teaching inference where reading is now available.

This is the same-pass rule broken by me, again, and the third time today the
sweep habit has had to catch my own work rather than somebody else's. Worth
recording as a pattern: **a commit that changes what the user sees makes the page
describing that view stale, and the page is never the file you are editing.**

The section now opens with *read the printed error first*, and keeps the question
for the case it still answers — a build older than `1.6.69`. Which, since the
thing that is broken is the updater, is the build most people reading that page
are stuck on.

## 1.6.70 - the updater should refuse before it fails, and that one needs MinGW

`1.6.69` makes the failure legible. The step after it is not failing at all:
`supported()` in `apps/notes-app/src-tauri/src/updater.rs` already refuses on
Arch, where the package manager owns the installation — and it does **not** ask
the question that matters on macOS, which is whether the application is somewhere
it can replace itself from.

Running from a mounted `.dmg`, or from a Gatekeeper-translocated path under
`/private/var/folders/…/AppTranslocation/`, the rename that swaps the bundle
returns `EXDEV` and the plugin gives up without even asking for a password. The
app currently offers the update, closes the workspace, downloads it and *then*
discovers this. It has everything it needs to know beforehand.

Queued rather than written, and the reason is the one that has now stopped two
pieces of real work today: this touches Rust, `clippy (windows)` cannot run on
this machine without MinGW, and `NOTES_NO_WINDOWS_CHECK=1` is only for commits
that do not touch Rust. The `reqwest` bump was the first at `1.6.55`.

The queue item names the shape so it is not re-derived: `supported()` answers
`false` when `current_exe()` resolves under `AppTranslocation` or `/Volumes/`,
and `update.unsupported` gains the sentence about moving to `/Applications` —
which the interface already has a place for, since that phase is rendered.

## 1.6.69 - the updater threw away the one thing that would have answered the question

Reported from use: *Install and restart* answers **"The update could not be
completed. Check your connection and try again."** The connection was fine. The
same message appeared in two other applications built the same way.

`stores/updater.ts` ended both failure paths with `catch { set({ phase: "error"
}) }` — the error caught and dropped. This is the defect `1.6.10` fixed in the
sync client, where twenty-nine `.map_err(|_| …)` threw away the cause and made an
intermittent undiagnosable by construction. Here it was one line, and it turned
every possible failure into one sentence that names the wrong cause.

**Nothing upstream was hiding anything.** `updater.rs` already does
`.map_err(|e| e.to_string())`, so the plugin's own text crosses the IPC and
arrives as the rejection value. It travelled the whole way and was discarded in
the last three metres.

The message it carries is the difference between two answers. On macOS the bundle
is replaced by renaming the running `.app` out of the way: `PermissionDenied`
escalates and macOS asks for a password, while **any other error returns
immediately with no prompt** — typically `EXDEV`, a rename across filesystems,
which is what an application launched from a mounted `.dmg` or from a
Gatekeeper-translocated path produces. *"Check your connection"* sends that user
into a retry loop; `Invalid cross-device link` sends them to `/Applications`.

So the detail is kept and shown, verbatim and untranslated, under the sentence
that is translated — an error paraphrased is a second error, and this is the line
somebody pastes into a report. The generic sentence stops blaming the connection
and names the likely cause instead, in both catalogues.

Three tests, proved non-vacuous: with the old `detail: null` behaviour restored
they fail, and pass again with it undone. They cover the install path, the check
path including that a new attempt clears a stale message, and a rejection that is
neither a string nor an `Error` — which is shown as JSON rather than swallowed,
because an unrecognised shape is worse to hide than to print.

The diagnosis this came from is written up in
[updater.md](docs/updater.md) at `1.6.67`; this is the half that means a user
does not have to read it.

## 1.6.68 - a second Windows intermittent, and it is the test that is wrong

CI failed twice today on `rate_limit_bounds_authenticated_requests`
(`windows-latest`), surrounded by green runs. **Both failing commits are
documentation-only**, so it is not a code regression — and it is a different test
from the Windows intermittent already queued.

The failure is `left: 200, right: 429` on line 340 of
`server/notes-server/tests/http.rs`: after sixty requests that must all pass, the
sixty-first must be refused and was allowed.

**The first mechanism I reached for was wrong, and checking is what caught it.**
Forty-one tests share one test binary and all speak to `127.0.0.1`, so the
obvious story is a shared per-IP budget — the same one that forced
`server/tests/smoke.py` to restart the process between phases. But
`Fixture::new` builds its own `api::Server` per test, so the buckets are
per-fixture and nothing is shared.

What is left is the limiter's **fixed one-minute window**. Sixty-one sequential
requests are only guaranteed to exhaust a sixty-per-minute budget if all
sixty-one land inside one window; if they straddle the boundary the counter
resets and the last one fits again. On a runner slow enough — this binary took
110 seconds there — that is not a rare accident, it is a coin flip the test has
been winning.

So the defect is in the test rather than in the limiter, which is worth stating
plainly: the rate limit behaved correctly both times.

Queued rather than fixed: the repair touches Rust, and the Windows cross-check
cannot run on this machine until MinGW is installed — the same block that parked
the `reqwest` bump at `1.6.55`.

## 1.6.67 - what "the update could not be completed" actually means, per platform

Reported from use: the banner shows the newer version, *Install and restart*
answers *"the update could not be completed"*, and the same happens in two other
applications built the same way. `updater.md` had nothing on it — the page
covered building, signing and publishing, and stopped where the user is.

**The feed is exonerated by the symptom itself.** A version was shown, so the
endpoint resolved, the JSON parsed and the comparison ran. Measured anyway:
`darwin-aarch64-app.json` is at `1.6.63` and its payload answers `200`.

Read out of `tauri-plugin-updater 2.11.0` rather than remembered. On macOS the
bundle is replaced in three steps — extract into `$TMPDIR`, **`rename` the
running `.app` out of the way**, move the new one in — and the middle step is
where the diagnosis lives:

- `PermissionDenied` escalates, so **macOS shows a password prompt**; failing
  after that gives *"Failed to move the new app into place"*.
- **Any other error returns immediately with no prompt at all**, and the usual
  one is `EXDEV`: a rename across filesystems, which `rename(2)` cannot do.

So one question splits it — *did macOS ask for your password?* No prompt means
the application is running from somewhere it cannot be moved out of: the mounted
`.dmg`, or `~/Downloads` still carrying the quarantine attribute, where Gatekeeper
App Translocation runs it from a read-only path under `/private/var/folders/…`.
The section carries the one-line `osascript` that prints where it is really
running from, and the `xattr -dr` that clears the attribute after moving it to
`/Applications`.

**That also explains the part that looked like coincidence.** Every Tauri 2
application replaces its bundle the same way, so an installation habit that
breaks one breaks all of them — which is exactly what "the same error in three
apps" is evidence for.

The Linux half is written from the same reading: `dpkg -i` through `pkexec` with
`zenity`/`kdialog`/terminal-`sudo` fallbacks, and the AppImage path needing a
temporary directory on the same device. With one measurement worth keeping — the
`.deb` upgrade over the pre-`1.0.0` `notes` package **works**, and
`dpkg --dry-run -i` on the published package says so in as many words. It did not
before `1.6.1`, and `/var/log/dpkg.log` on this machine still holds the
`half-installed` → `not-installed` pair from an attempt on 16/09.

## 1.6.66 - macOS is published, and three commits today said it was not

`1.6.57`, `1.6.59` and `1.6.60` corrected the README's status, the README's
install instructions and the runbook's platform table to say macOS had no
download. Measured now, over HTTPS:

| Feed | State |
|---|---|
| `darwin-aarch64-app.json` | **1.6.63**, and its `TuraNotes.app.tar.gz` answers `200` |
| `linux-x86_64-deb.json` · `linux-x86_64-appimage.json` | **1.6.53** |
| `/p/tura-notes` | shows both versions and a `.dmg` — no longer *In preparation* |

**The measurement that produced those three commits was correct when it was
taken and was stale within hours.** A publish ran while this round was working:
the Linux feeds moved from `1.6.3` to `1.6.53` and a macOS feed appeared where
there had been a `404`. All three pages are corrected back, to what is true now
rather than to what they said before.

**And the reason I gave for the block was wrong**, which is the part worth
keeping. I reported the publish as blocked on a missing updater key, having
checked `./signing.env` and `~/.config/tura-notes/build.env` and found neither.
Those two hold the **macOS notarisation credentials**.
`tools/updater-release.py` falls back to `~/.config/tura-notes/updater.key`,
which has existed since 16/09 — so the key was never missing, and checking two
paths that were not the key's path is not the same as checking for the key.

The lesson is narrower than "measure": read what a script actually reads before
reporting what it cannot find.

## 1.6.65 - the rest of the test counts, swept and mostly right

Having found `ACCEPTANCE-0.1b.md` undercounting by half at `1.6.64`, the same
sweep across every `N tests` claim in `docs/`: sixteen of them.

**Thirteen were correct**, and worth saying so rather than only reporting the
misses. Every per-file count in `ACCEPTANCE-0.1d.md` checks out against the files
— `Menu.test.tsx` 14, `DialogHost.test.tsx` 6, `About.test.tsx` 4,
`ui.narrow.test.ts` 4, `markdown-actions.test.ts` 14, `switch.rs` 6 — and so does
`notes-markdown --test xss` at 22. Three more are dated snapshots inside
verification records (`0.14.0`'s smoke, `1.1.0`'s verification) and are correct
*as records*: they say what a past run measured, which is what a record is for.

**Two were stale, both in `ACCEPTANCE-0.1a.md`**, and both the same number:
`cargo test --workspace` recorded as **123 tests** where it is now **526**.

The criterion that count sits under is *"passes with no Tauri"*, and that is still
met — the number was never the claim. But a measurement left alone for four
hundred versions stops reading as a measurement and starts reading as a property
of the suite, which is how somebody later concludes the suite shrank. Both
occurrences now carry the original beside the new one, as `1.6.64` did.

## 1.6.64 - an acceptance document undercounted its own test suite by half

`ACCEPTANCE-0.1b.md` said *"`cargo test --workspace` is **262 tests**; `npm test`
is 8"*. Measured now: **526** and **127**.

A count in an acceptance document is a measurement with a date attached, and this
one had stopped being either — it carried `0.9.1`'s numbers with no sign they
were a snapshot. The direction matters: understating automated coverage by half,
and the frontend suite by sixteen times, makes a reader think the machine-checked
half is thinner than it is, and reach for a manual walk that already exists.

Re-measured rather than adjusted: both suites run locally, and the CI matrix
claim — green on Ubuntu, macOS, Windows and Arch — was re-checked against run
`8fd6b0e` at `1.6.63`, eleven jobs green. The original stamps stay visible beside
the new ones, because a measurement that quietly replaces its own history stops
being evidence.

`ACCEPTANCE-0.1a.md` carried the same matrix claim at `0.7.3` and gets the same
treatment, with the sentence that actually matters sharpened: three more green
operating systems do not close the capability matrix, because **the gap is a
filesystem**. There is still no run on SMB, NFS, exFAT or FUSE, so those rows of
`ARCHITECTURE.md` §11 remain asserted rather than observed.

## 1.6.63 - the page every session reads first said it was last reviewed fifty versions ago

`CLAUDE.md` opens by naming the reading order, and `.continue/README.md` is
first: *the queue — where we stopped, **always first***. Its own header said
*"last reviewed 12/09/2026, repository at `1.1.0`"*. The repository is at
`1.6.62`, and rows in that table have been edited four times today.

A stale review stamp on the first page of the reading order is worse than no
stamp. It invites a session either to distrust rows that are correct, or to trust
rows that changed underneath it — and there is no way to tell which from the
page.

Reviewed for real, then stamped: every row checked against the thing it names.
Three were incomplete rather than wrong.

**0.4 did not say why nothing has been seen running.** It listed what remains as
though it were all pending work, when the whole list is behind one firmware bit —
`kvm_amd` refused by `SVMDIS` in `MSR_VM_CR`, which only the UEFI clears. The SDK
side is finished: emulator, platform-tools, the `android-35;google_apis;x86_64`
image and an AVD all exist. Reading the row before, you would have concluded the
Android work had barely started.

**0.6 named only the acceptance.** It now also carries the gap `1.6.58` wrote
into `0.6-sync.md`: broader retention, mobile lifecycle and device acceptance,
named as open in three contracts and specified in none, turning on three product
questions.

**MinGW had no row at all**, despite having already blocked real work — the
`reqwest` bump of `1.6.55`, tried, measured and reverted because
`clippy (windows)` cannot run here and the escape hatch does not cover a commit
that touches Rust. Dependabot's pull request is still open on it.

## 1.6.62 - the agent instructions understated the project by a whole milestone

The sweep that found the macOS claim in three places, turned on the milestone
count. `README.md` was corrected at `1.6.57`; `CLAUDE.md` and `AGENTS.md` said
the same thing and were not.

*"Milestones 0.1a–0.1d, 0.2, 0.3 and 0.5 are implemented"* — **0.7 is missing**,
and it is missing from a paragraph that then spends twenty lines on individual
`0.20.x` sync blocks. Remote MCP shipped at `1.6.5`, has an `ACTIVE` contract, an
acceptance page and an end-to-end smoke in CI as of today. An agent reading its
own instructions would not know the endpoint exists.

The acceptance line in the same paragraph had the second half of the same
problem: *"owner verification remains tracked in the acceptance documents"* is
true and says nothing about scale. There are eight of them and not one box is
ticked, which is the fact that decides whether a session treats "implemented" as
"finished".

And the sentence naming broader retention, mobile lifecycle and device
acceptance as open now says where that lives — `.continue/0.6-sync.md`, as the
gap `1.6.58` wrote there, with the three product questions it turns on. Naming
open work in an instruction file without saying where its specification is, is
how the reader concludes there must be one.

Both twins, byte-identical below the H1, checked by the gate.

Two claims were swept in the same pass and came back correct: the eight MCP tool
names in `crates/notes-mcp/src/lib.rs` are exactly the eight the roadmap and the
contract list, and the sixteen interface areas `docs/README.md` advertises are
the sixteen rows `ACCEPTANCE-0.1d.md` holds.

## 1.6.61 - two pages still described an ADR with the word the ADRs stopped using

The same sweep method as `1.6.60`, turned on the other facts corrected today.
Three came back clean — the product name, the milestone count, the removed
`packages/` directory — and one did not.

`ACCEPTANCE-0.1c.md` and `DECISIONS-0.1c.md` each say *"ADR-015 is `ACTIVE`"*.
Since `1.6.49` no ADR is `ACTIVE`: the vocabulary is `PROPOSED`, `ACCEPTED`,
`SUPERSEDED`, `REVERSED`, and `tools/adr-status.py` fails the gate on anything
else. The file being described was normalized; the two sentences describing it
were not, so a reader following either link arrives at a status word that
contradicts the page they came from.

`adr-status.py` cannot catch this — it checks the decision record, and these are
other documents talking *about* it. What caught it is the sweep, which is the
point: a vocabulary change lands in one file and is quoted in others, and the
quotes are the half nobody edits.

## 1.6.60 - the third place that said macOS was published, found by sweeping instead of reading

`1.6.57` fixed the README's status line, `1.6.59` fixed the install instructions
four paragraphs below it, and the second fix only happened because the first one
was wrong in the same file. So this time the claim was swept for across every
tracked document rather than corrected where it was noticed.

That found a third: `runbook.md`'s platform table, where the macOS row opened
with **published**. The runbook is the operator's page — the one somebody reads
to find out what this repository actually ships — so it was the worst of the
three to be wrong, and the one nobody had looked at.

Corrected to what is measurable: built, signed and notarised, and served from
nowhere. No Release carries a `.dmg`, there is no macOS updater feed, and
`/p/tura-notes` reads *In preparation*. The rest of the row was right and stays —
it is produced locally because the signing certificate lives in a keychain rather
than a repository secret, which is ADR-070 and remains the correct arrangement.

**The lesson is the method, not the row.** A fact that appears in one document
appears in three, and correcting the instance in front of you leaves the others
saying the old thing with the same authority. Three commits were spent learning
that on one claim; the sweep took one command.

## 1.6.59 - the install instructions still sent macOS users to a download that is not there

`1.6.57` corrected the README's *Status* section, which claimed macOS was
published. It did not correct *Install*, four paragraphs below, which told people
to fetch a signed `.dmg` from `/p/tura-notes` and gave them the command to check
its hash.

That is the same-pass rule broken in the commit that was applying it, and this
one had teeth the other did not: a status line that overstates costs a wrong
impression, an install instruction that cannot be followed costs somebody's
evening. They go to the page, find *In preparation*, and conclude the project
does not ship.

It now says macOS has no download yet, in the first sentence, and points at
`./build-local.sh` — which is real, documented further down the same file, and
the way the `.dmg` is produced in the first place. The hash command stays, framed
as what to do when the download lands rather than as a step in a flow whose first
step does not exist.

Nothing was changed about Linux: the `.deb`, the AppImage and the Arch package
are attached to every minor Release and the instructions for them were already
accurate.

## 1.6.58 - three documents said work was queued; the queue had never heard of it

Two governance pages disagreed with the queue, and one of the disagreements was
hiding unspecified work.

**The roadmap said 0.7 was still queued.** It left `.continue/` at `1.6.5`, and
`.continue/README.md` says so in a paragraph of its own. A reader takes whichever
page they opened, which makes two pages disagreeing worse than either being wrong
alone. The header also listed five milestones as retaining owner acceptance when
there are eight, each with its own walk and none of them ticked.

**`SYNC-0.6.md` said retention, two-device and receiver-edge-case work was
"explicitly queued" in `.continue/0.6-sync.md`.** That file holds the owner
acceptance and nothing else — measured, and its history is clean: the cloud
deployment left when it was done at `1.3.8`, and nothing else was ever removed.
So the three categories were not dropped from the queue; they were never written
into it.

The work itself is real. Two sections of that same contract end by naming broader
retention and device acceptance as open, and `CLAUDE.md` says *"broader
retention, mobile lifecycle and broader device acceptance remain open"*. Named in
three contracts, specified in none — which is how work becomes folklore, and
then becomes an argument about what was always intended.

**The queue now carries it as a gap rather than a specification**, because I do
not know what the specification is and inventing one would be worse than the
silence it replaced. What the item does say is what has to be decided, and that
these are product calls rather than engineering ones: how long the server keeps a
revision every device has applied, what happens to the queue when the mobile
application is killed by the system, and what counts as an accepted device beyond
pairing. That is the shape of a queue item — the thing that does not exist yet,
in the only place it can live.

## 1.6.57 - the front door understated what is built and overstated what you can download

`README.md` is what someone reads first. Two claims in it had drifted in opposite
directions.

**It stopped counting at 0.3.** *"Milestones 0.1, 0.2 and 0.3 are implemented"*
has been true and incomplete since `0.18.0`: there is also a self-hosted REST
server, device synchronization with causal revisions and explicit conflict
resolution, and the same eight agent tools served over the network as well as
over stdio. Two and a half milestones of work were invisible to anybody who
only read the front page. The acceptance line had the same shape — it named
three pending walks where there are seven.

**It said macOS is published, and nothing is downloadable.** Measured rather
than assumed: no GitHub Release carries a `.dmg` (checked `1.4.0`, `1.5.0` and
`1.6.0`), there is no macOS updater feed — `darwin-aarch64*.json` answers `404` —
and `/p/tura-notes` still reads *In preparation*. The build exists, signed and
notarised; what does not exist is a place to get it. That distinction is exactly
the one `1.6.32` had to draw in `updater.md`, and the README was making the same
conflation in the most public place in the repository.

What replaced it says what is true in both halves: the `.deb`, the AppImage and
the Arch package ship on every Release with live updater feeds at `1.6.3`, and
the macOS half names the missing step and links where it is tracked.

An overstatement on a front page is worse than on an internal one. Internally it
costs a wrong assumption; here it costs somebody going to look for a download
that is not there and concluding the project does not work.

## 1.6.56 - the permanent specification still called the product's name provisional

`docs/SCOPE.md` opened with `# SCOPE — Notes (nome provisório)`. The name stopped
being provisional at `1.0.0` on 11/09: `brand.md` is `ACTIVE` and decides it,
226 Releases carry it, the application calls itself that, and the icon and logo
are committed under it.

The document calls itself *the permanent product specification*, which is the
whole reason the line mattered. A specification that describes the product's own
name as a placeholder invites a reader to treat everything under it as equally
unsettled — and `docs/README.md` points at this page as *"the durable
specification and current implementation boundary"*.

It was the only occurrence anywhere: swept for *"nome provisório"*, *"provisional
name"* and *"working title"* across every tracked document, and nothing else
carried it.

**The Portuguese body stays.** The language rule says what already exists is not
rewritten for the rule's sake and that an edit lands in English; this header was
already the English part of the file, and it is where the edit landed. Rewriting
457 lines of specification to change a title is not the exchange the rule asks
for, and the header now says so rather than leaving the mix looking accidental.

## 1.6.55 - the reqwest bump is reverted, and the gate was red for the right reason

`reqwest` is pinned exactly — `=0.13.4`, by
[ADR-046](docs/decisions.md#adr-046--device-transfer-uses-durable-queues-before-source-application),
which says *"use pinned reqwest 0.13.4"* alongside the properties that matter:
rustls with the ring provider, bounded responses, timeouts, no redirects, no
automatic retries, no inherited proxies. Dependabot has had a pull request open
for `0.13.5` since 14/09.

Tried, measured, reverted. `cargo update -p reqwest --precise 0.13.5` does not
move one patch version: it drags `windows-core 0.61.2 → 0.62.2`,
`base64 0.22.1 → 0.23.1` and `getrandom 0.3.4 → 0.4.3` with it. Two of those are
major bumps and one is crypto-adjacent, under the dependency that carries every
device sync request.

**The gate then went red for exactly the right reason.** `clippy (windows)`
reports `FAILED, not run — no MinGW C compiler`, and the rule this round has been
working under is that `NOTES_NO_WINDOWS_CHECK=1` is only for a commit that does
not touch Rust. This one touches Rust *and* moves `windows-core`, which is the
single change most likely to break the target that cannot be compiled here.

CI has a native Windows job that would cover it. Reaching for that to get past a
local rule is how the local rule stops meaning anything, so the change is parked
with the command that unblocks it — `sudo apt install gcc-mingw-w64-x86-64` —
rather than pushed with a justification.

Nothing is left half-applied: `Cargo.toml` and `Cargo.lock` are back at `0.13.4`
and the gate is green again. The `lucide-react` half of the same sweep did land,
at `1.6.54`, because it touches no Rust and no pin.

## 1.6.54 - update lucide-react to 1.45.0

The icon set the interface draws every control from. Two minors behind, with a
Dependabot pull request open since 14/09 that nobody was going to merge, because
this repository takes dependency bumps by hand as versioned commits — `1.1.6` for
`uuid` and `1.1.7` for `trash` are the shape — rather than through a merge commit
that cannot carry an `X.Y.Z` subject.

`npm audit` reports zero vulnerabilities before and after, so this is currency
rather than a fix. The whole gate is green on it, including the frontend suite
and the build, which is what the update is being checked against: `lucide-react`
is imported by the rail, the explorer toolbar, the tab bar and the note header,
so a renamed or removed icon fails the TypeScript build rather than rendering a
blank.

## 1.6.53 - the signing script was being run by a shell that cannot read it

With `minisign` installed, `cotenant.py` got twenty-eight lines further into the
CI run and stopped on the next thing: `sign-server-release.sh: 18: set: Illegal
option -o pipefail`.

The test invoked the script as `sh <script>`, two lines after asserting the file
is executable. The script declares `#!/usr/bin/env bash` and uses
`set -o pipefail` and `${BASH_SOURCE[0]}`, neither of which dash has — and
`/bin/sh` is dash on Debian and on the runner both.

**What made this survive is that dash's behaviour differs by version.** Locally
it printed `Bad substitution` at line 19, carried on, and reached the refusal the
assertion looks for, so the check passed. On the runner it printed the
`pipefail` error at line 18 and never got there. Same test, same shell family,
opposite results — green here and red there, which is the worst of the four
possible combinations, because the local gate then certifies the thing CI is
failing on.

It runs through its own shebang now, which is also what a person does when they
follow `OWNER-ACTS.md` §1. Verified locally: the co-tenant smoke passes with the
script invoked directly.

The Portuguese strings the script prints are left alone. They are pre-existing
and the language rule does not ask for a rewrite of what already exists — only
that an edit lands in English. Translating them is a separate change, and
bundling it here would bury a CI repair inside a rename.

## 1.6.52 - CI had been red for forty-seven consecutive runs, and the local gate hid it

`server HTTPS container` failed on every push since `1.6.0` — the commit that
made `server/tests/cotenant.py` sign and verify a throwaway artifact with a real
`minisign`, which is the only honest way to test the deploy's refusal path
(ADR-081). The runner does not ship `minisign` and nothing installed it, so the
step died on `FileNotFoundError: 'minisign'` before reaching a single assertion.

Measured: 74 of the last 100 runs failed, the last green one is `dcdd1fa`
(`1.5.7`), and every run after it is red. Forty-seven in a row, about sixteen
hours and fifty versions.

**The local gate stayed green the whole time**, because `minisign` is installed
on this machine — the same missing dependency was noticed locally, fixed locally,
and never fixed where it also mattered. A red CI that nobody reads is worse than
no CI: it is a signal that has been trained into noise, and the next real
regression lands in the same colour.

One line installs it, with the story in a comment so it does not get tidied away.

**This was found by `1.6.51`, one commit earlier, and not by looking at CI.**
That commit added `server/tests/mcp.py` to this job and I watched the run to
check the new step actually passed there — which is when the job turned out to
have been failing on something else entirely, for reasons that predate today.
Watching a run because *my* change might break it is what surfaced forty-seven
runs of somebody else's breakage.

## 1.6.51 - the remote MCP smoke ran in the gate and in no workflow

`.github/workflows/ci.yml` carries a comment explaining why some checks are
duplicated there rather than left to `tools/check.sh`: *"lists drift: every
check below existed in `check.sh` and in no workflow, so a pull request that
broke one was merged green."* Measured against the two lists, it had drifted
again — four scripts deep.

Three are mine, added today: `doc-links.py`, `adr-status.py`, `doc-index.py`.
**The fourth is older and worse: `server/tests/mcp.py`**, milestone 0.7's only
end-to-end proof — a real process, a real handshake, the catalogue filtered per
credential, an unauthenticated call refused — ran locally and in no workflow at
all. A pull request breaking `POST /v1/mcp` merged green, and had been able to
since `1.6.5`.

It now runs in `server HTTPS container`, beside `cotenant.py`: both want the
`target/debug/notes-server` that job already builds, and neither wants the
compose stack.

**And the list stops being maintained by memory.** `tools/ci-parity.py` reads
every `tools/…` and `server/tests/…` script out of `check.sh` and fails unless
each appears somewhere under `.github/workflows/`. It deliberately does not check
*how* or *in which job* — placing a check is judgement about toolchains,
containers and what is on disk, and only presence is mechanical. A script that
genuinely must not run in CI goes in `EXCLUDED` **with its reason**, which turns
an invisible omission into a sentence somebody wrote.

Proved non-vacuous: deleting one line from the CI list makes it fail by script
name, and restoring it passes at 19 scripts.

## 1.6.50 - three documents were not in the index, and one of them I wrote

`docs/README.md` is the index — the page somebody opens to find out what has been
written down here. Three pages were not in it: `OWNER-ACTS.md`, `MOBILE-0.4.md`
and `brand.md`.

**`OWNER-ACTS.md` is mine.** Written at `1.6.20`, extended at `1.6.31`, cited
from `ACCEPTANCE-0.5.md`, `ACCEPTANCE-0.4.md` and the queue — and never added to
the index, across four days and two passes that were otherwise careful about
fixing what they made stale. A document found only by somebody who already knows
its filename is, for a record that exists to be found, close to not having been
written.

`tools/doc-index.py` joins the gate: every `.md` at the top of `docs/` is linked
from the index. Proved non-vacuous — an empty page dropped into `docs/` fails it
by name and removing it passes.

`docs/history/` stays out of scope on purpose. The index links that directory as
a whole and says why: superseded planning drafts kept for provenance, never
implementation authority. Listing three dead pages beside thirty live ones in the
place a reader browses would make the index worse, not more complete.

One same-pass repair caught while editing the file: the *where a new document
goes* table still said an ADR is recorded `ACTIVE`, which `1.6.49` changed to
`ACCEPTED` an hour earlier. It now names all four ADR words and says they are
deliberately not the five a document carries.

## 1.6.49 - the decision record used two words for the same state, twenty-six times

`docs/decisions.md` is the file every *"do not re-litigate a decided direction"*
points at, and its status line is how a reader tells a decision in force from one
that was replaced. It carried two words for the same state: `ADR-043` through
`ADR-068` — one contiguous block of twenty-six — said `ACTIVE`, and every ADR on
either side of that block said `ACCEPTED`. `ADR-039` said
`Accepted, implemented in 0.14.0` in a third shape again.

This is the argument `tools/doc-status.sh` already makes about the other
vocabulary, one file along: a second word for one state is a word the reader has
to interpret rather than look up.

**The ADR words are deliberately not the document words, and that is now written
down.** A document is `ACTIVE` because somebody is deciding whether to build
against it *now*; an ADR is `ACCEPTED` because a decision was taken *then*, and
it stays taken after something replaces it. `ACTIVE` on an ADR reads as a claim
that the decision is still in force — a claim about the code, when the ADR is the
argument for that code rather than a report on it. The preamble names the four:
`PROPOSED`, `ACCEPTED`, `SUPERSEDED`, `REVERSED`.

That distinction is why the preamble's mention of `SUPERSEDED` is **not** a
vocabulary violation, which is what it looked like on the way in. Measuring
before editing is what kept a correct line from being "fixed".

`tools/adr-status.py` joins the gate: every `## ADR-` block carries a
`**Status:**` line and its word is one of the four. Proved against both failure
shapes before shipping — an ADR with `ACTIVE` and an ADR with no status line each
fail by name, and the file passes at 84 ADRs once restored.

## 1.6.48 - three citations named a file that exists and is not the one they point at

Sweeping for live documents that link into superseded ones — the defect found in
`product.md` at `1.6.47` — turned up seven links and three defects. The other
four are correct and stay: `ARCHITECTURE.md` explaining what it replaced,
`docs/README.md` indexing it, and two pointers at `MOBILE-0.4.md` that already
label it `PROPOSED` in their own text.

**`roadmap.md` and two ADRs wrote `[architecture.md]` and pointed at
`architecture-v1.md`.** `architecture.md` does not exist and `ARCHITECTURE.md`
does, so the link text names the live document while the link goes to the
`HISTORICAL` one — whose own banner says *do not build against this file*. A
reader who trusts link text lands in a superseded architecture believing it is
current, which is precisely what the status vocabulary is for. The text now says
`architecture-v1.md`, and the roadmap says out loud that it is the historical
page and why the reasoning lives there.

**The index was stale from yesterday, and by my own hand.** `docs/README.md`
still carried `product.md` as `PROPOSED` and described it as *"the accessible
product narrative for the original plan"* — `1.6.47` promoted the document and
did not update the page that indexes it, which is the same-pass rule broken in
the pass that was fixing a status.

**And it labelled `architecture-v1.md` `SUPERSEDED`**, a word that is not one of
the five. `tools/doc-status.sh` carries the story in a comment: that file
declared `SUPERSEDED` for a while, *"unambiguous to a human, and a word the
reader has to interpret rather than look up"*, and was changed to `HISTORICAL`.
The index kept the retired word, so the vocabulary was six words wide in the one
place a reader browses them side by side.

**No new gate rule for this class.** The sweep found four legitimate links to
three defects; a check with that ratio gets an exemption list longer than its
findings and then gets skipped. The cheap half is already mechanical — the link
checker proves the file and anchor exist — and the half that is left is judgment
about whether a reader would be misled, which is a review, not a test.

## 1.6.47 - the page you must read before changing product behaviour was formally powerless

`docs/product.md` declared `Status: PROPOSED` and opened with **"Nothing
described here has been built yet."** True the day it was written; false since
the desktop MVP, the index, knowledge, self-hosting, sync and remote MCP all
shipped.

**The status was not a formality.** Golden rule 2 says an `ACTIVE` document wins
a contradiction and a `PROPOSED` one does not — so the page `CLAUDE.md` names as
the thing to read *before changing product behaviour* was, on paper, the page
that gives way to anything disagreeing with it. That is the opposite of its job,
and it had been that way silently.

Promoted by its own rule rather than by decision: the header already said *a
section becomes `ACTIVE` when its code exists and works*, and the specification
this page was the worked-out form of left `.continue/` when the work was produced.

**The promotion names what it does not claim**, because that is the only honest
way to flip a whole document at once. The mobile application of §5 is still not
shipped — the responsive layout, the drawer and the Markdown row exist on the
desktop build and the Android project compiles, but nothing installs on a phone
yet. Everything in §15 is absent by decision, not pending.

Two smaller repairs in the same header. It called the project `notes`, which it
stopped being at `1.0.0`. And *"how it is built is in architecture.md"* linked
`architecture-v1.md` — the `HISTORICAL` one, whose own banner says **do not build
against this file**. A live document routing readers into a superseded one is the
failure mode the status vocabulary exists to prevent, and it was doing it from
its first paragraph.

## 1.6.46 - the self-hosting guide had no entry for the failure a third device causes

`SELF-HOSTING.md` §*When it does not work* is where somebody goes when their
setup misbehaves. It covered the address format, the private-range refusal,
`403 https_required`, `413` and a certificate that never issues — and said
nothing about the two failures a real multi-device deployment actually produces.

**`429`, and one device starving the others.** There are two budgets: 60 requests
a minute per credential and 120 per client address. Behind a front that does not
forward the client's address, every device shares one bucket — past three active
devices that is tighter than the per-credential limit each already has, so a
machine doing its first sync locks the rest out. Caddy and `mod_proxy` append
`X-Forwarded-For` by themselves; nginx does not. With a CDN proxying the name
there are two proxies and `NOTES_SERVER_TRUSTED_HOPS=2` says so — too high reads
an entry the client supplied and makes the budget forgeable, too low collapses
it back into the symptom you started with.

**A CDN in Flexible mode, which nothing can detect.** The guide already explains
the missing `X-Forwarded-Proto`; the worse case is the header being sent and
being a lie. Under Cloudflare's Flexible, the browser's half is encrypted, the
CDN-to-origin hop is plain HTTP, and the front asserts `https` anyway — so the
server issues HSTS and accepts the request. It is written as something to go and
look at rather than something that will fail, because that is exactly the
property that makes it dangerous.

Both were already in `SERVER-0.5.md`, which is the operator reference. They were
missing from the page a person reads when something is wrong, which is the page
that decides whether they find them.

## 1.6.45 - the changelog is checked too, and the first way of exempting it was wrong

`1.6.43` skipped `CHANGELOG.md` entirely, reasoning that the file is never
rewritten so a broken link in a published entry has no legal repair. That reason
holds for the history and not for the top of the file: the entry being written
*right now* is the only one a broken link can still be kept out of, and it was
the one going unchecked.

So the file is checked, with three published entries exempted by name. Two
breakages exist and both are genuinely unrepairable: `0.2.0` links
`docs/architecture.md`, which was later renamed to `ARCHITECTURE.md`, and `0.3.2`
cites ADR-009 and ADR-010 with no anchor — a rule that did not exist until
`1.6.44`.

**The first exemption keyed on line numbers, and that was wrong by
construction.** This file grows at the top, so every new entry pushes every
historical line down and silently un-exempts it; the next commit would have
turned the check red for reasons nobody could fix. Caught by testing the guard
rather than by reading it: inserting two lines to prove a new broken link fails
also made the three pinned lines miss.

Keyed by the version heading instead, an entry carries its exemption wherever it
ends up. Proved both directions: with two lines inserted at the top, the
historical exemptions still hold and only the two newly-introduced breakages are
reported.

`doc-links.py` now covers 69 documents.

## 1.6.44 - twenty-three ADR citations linked the file instead of the decision

`CLAUDE.md` states the rule the decision record runs on: *do not re-litigate a
decided direction — link the ADR*. Twenty-three links wrote `[ADR-071]` and
pointed at `decisions.md` with no anchor, landing the reader at the top of a
2,600-line file holding eighty-odd decisions.

That resolves, so `1.6.43`'s checker passed it, and it is still the wrong link. A
citation that makes somebody search for the decision they were just pointed at is
a citation that gets skipped — and the direction gets re-litigated, which is the
one outcome the rule exists to prevent.

All twenty-three now carry the anchor, derived from the ADR headings rather than
typed: `README.md`, `ARCHITECTURE.md` (eight of them), `roadmap.md`,
`updater.md`, three acceptance and decision pages, and `.continue/README.md`.

**And the class is closed rather than cleaned.** `doc-links.py` gains one rule: a
link whose text is exactly `ADR-<n>` and whose target ends in `decisions.md`
without a fragment fails the gate. Proved non-vacuous before shipping — reverting
one anchor made the check fail with that file and line, and restoring it made it
pass.

This is the second class of documentation error to become mechanical in two
versions, and both were found the same way: by noticing that a correction being
made by hand had been made by hand before.

## 1.6.43 - a broken anchor renders as the top of the page, which reads as a working link

`tools/doc-links.py` joins the gate. It resolves every relative link in the
tracked documentation — the file, and the `#anchor` when there is one.

The anchors are the half that rots. A renamed file is loud; an ADR heading
reworded by one word silently orphans every `#adr-0xx--…` pointing at it, and
GitHub answers a missing anchor by scrolling to the top of the page. The reader
gets a page, decides they misread the link, and moves on. This repository cites
ADRs by anchor more than a hundred times from `CLAUDE.md` and `AGENTS.md` alone,
and the rule that makes those citations load-bearing — *do not re-litigate a
decided direction, link the ADR* — is one broken anchor away from pointing at
nothing.

**It found one, and it is the shape of the problem.**
`docs/history/architecture-proposal-v0.1.md` linked to
`#5-o-que-preciso-que-voce-confirme`; the heading is *"O que preciso que **você**
confirme"*. GitHub keeps accented letters in a slug, so the anchor was one
missing circumflex from correct and had been silently landing at the top of a
400-line document.

Three exclusions, each with a reason rather than a shrug. **`fixtures/`** is test
data whose links are broken on purpose — `javascript:` URLs, `file:///etc/passwd`,
a note pointing at a neighbour that does not exist — and a checker that
"fixes" it destroys the XSS corpus. **`CHANGELOG.md`** is never rewritten, so a
broken link in a published entry has no legal repair and reporting it every run
would teach everyone to ignore the check. **Code** is skipped inside fenced
blocks and inline spans, because `[Server](infra/server.md)` shown as *syntax* is
documentation of a format; `product.md` and `SCOPE.md` both do that and both are
right to.

One path is allowlisted as expected-missing with its reason:
`server/cotenant/notes-server.pub`, which `SELF-HOSTING.md` names and which does
not exist until the owner performs OWNER-ACTS §1. A page has to be able to say
where a file will appear.

Two details the implementation earns its comments for. The slug turns **each**
space into a hyphen rather than collapsing runs — an em dash between two spaces
leaves and the two spaces both become hyphens, which is why every ADR anchor here
carries a double one, and collapsing reports all of them as broken. And
`git ls-files` is read with `-z`: without it git quotes any path containing a
non-ASCII byte, and `fixtures/edge-cases/` exists precisely to hold those.

No network: external links are not fetched. A checker that fails on a train is a
checker that gets skipped.

## 1.6.42 - the page you configure MCP from did not mention the second transport

`KNOWLEDGE-0.3.md` is where somebody goes to set up an agent against their notes:
the binary, the config file, the `mcpServers` block, the scope and permission
rules. Since `1.6.5` there is a second way in — `POST /v1/mcp` on the
self-hosted server — and this page said nothing about it. `MCP-0.7.md` links
here; nothing linked back.

The cost of that gap is specific rather than tidy: somebody running the server
and wanting an agent on another machine would read this page, find only a local
process and a config file, and conclude they need to expose something. They do
not.

The new section says what is shared and what is not, because the shared half is
the whole design. One catalogue, the same eight tools, the same permission
filter, the same `AgentService` — `tools()` lives in the library and both
transports call it, so a schema cannot drift between them. What differs is only
how the caller is identified: a JSON config file here, a bearer credential the
server already issues there. Neither changes what an agent can do to a note.

It also restates the thing a reader might fear when they hear "network
transport": the desktop application still opens no port, which is ADR-007 and is
not what shipped at 0.7.

## 1.6.41 - the queue item for the 0.1d walk still asked for ten areas

`.continue/0.1d-interface.md` is the item that will be closed when the owner
walks the interface, and it named the walk as *"I1–I10 e os fluxos U1–U12,
C1–C14"*. The I table has been I1–I16 since `1.6.27`.

A queue item that undercounts the work is worse than one that overcounts: the
person walking it stops at I10, ticks the item, and the six rows added since are
never walked by anybody — while the document they live in says they are pending
and the queue says the milestone is done.

Corrected, with what the six are and the one thing worth knowing before starting:
**three of them need no phone.** The drawer is decided by window width rather
than by platform, so narrowing a desktop window past 720px and back walks the
boundary in both directions, which a device — always on one side of it — cannot.

`0.2-indice.md` was measured in the same pass and is right: it says X1–X13 and
the table ends at X13.

## 1.6.40 - the file GitHub shows to a vulnerability reporter still carried a template TODO

`SECURITY.md` is the path GitHub recognises — it is what turns on *"Report a
vulnerability"*, and the first thing an outside reporter reads. Its *Supported
versions* section was still the skeleton's:

```
<!-- Replace with this project's real support window, or keep the line below if
     there is no released artefact yet. -->
```

There are 214 Releases and a signed desktop updater serving live feeds, so *"no
released artefact yet"* has been false for some time — and an HTML comment
telling the reader to go and write the section is visible to anyone who opens the
raw file.

The real window, measured rather than described: `origin/master` is the only
branch this project publishes from — the only other remote branches are
Dependabot's — and every fix has shipped forward as a new `X.Y.Z` with its own
Release. So the section now says that, and says what follows from it: nothing is
backported, an installed build gets the fix through the updater, and *"is my
version affected?"* is answered by the version number rather than by a support
matrix.

It also still called the project `notes`, which it stopped being at `1.0.0` — on
the one page where the name is read by someone who does not otherwise know this
repository.

## 1.6.39 - the permission posture's own record said no grant had ever been made

`.claude/README.md` carries a table for every permission granted to the agent —
what, when, why and how to revert — because, in its own words, *"a norm that does
not match the artefact is a defect"*, illustrated with a sibling repository whose
guide claimed `git pull` was pre-authorised when no such rule existed.

The table said `_(nothing yet)_`. `settings.json` has carried a grant since
05/09/2026: the four read-only `gh` entries — `repo view`, `pr list`,
`issue list`, `api repos/` — with their ADR-019 reason and their revert, written
into the file's `_comment` and never surfaced where the norm says to surface it.
So the defect the page warns about was in this repository, on the page that warns
about it, for two weeks.

Recorded properly now, with the revert spelled out: deleting the four lines does
not disable the guest clause, it just makes it ask each time.

The page also gains what is *still* not granted, checked against the file rather
than remembered — no build, no test runner, no package manager, no database
client, no network fetch, with `sudo`, `gh repo edit` and `gh repo delete` in
`ask`. That half was accurate and is now verifiable without opening the JSON.

Both files still called the project `notes`, which it stopped being at `1.0.0`.

## 1.6.38 - the conformance check told you to run the command whose default can be wrong

§7 of the runbook is the four commands that answer "does this repository still
conform", and the fourth is `./tools/release.sh --backfill --dry-run`. `1.6.36`
established that the script's automatic choice of history is right on `master`
with `origin/HEAD` set, and silently wrong in a worktree on a side branch without
it — where it audits a `version.md` that was never pushed.

A conformance check that can report a clean repository from the wrong history is
worse than no check, because its output is what someone quotes. §7 now sets the
pointer first, in a line that is a no-op when it already exists, and says why
rather than leaving a command nobody understands in a list of four.

Running the four here, after the pointer was set: the twins are identical,
`version.md` is a bare `X.Y.Z`, `settings.json` parses, and 212 versions all have
tags and Releases with none missing.

## 1.6.37 - the product document still listed sync as something the product does not do

`CLAUDE.md` says to read `product.md` before changing product behaviour. Its §15,
*Not in the first version*, exists because "an unstated exclusion is read as an
oversight" — and it listed `sync`, which has been implemented through `0.20.20`
and was given a twenty-six-step acceptance walk two days ago.

Moved out, with where it went and what it cost. The answer to "what did §2 give
up for it" is **nothing**: sync is opt-in, off by default, and goes to a server
the user runs, which is what §2 already said about everything above the base
product.

**The two neighbours it used to sit beside stayed**, and that is the part worth
writing rather than just deleting a word. `user accounts` and `an official cloud
server` are not pending work — they are the two entries on that list §1 will not
trade. A list that quietly loses an item teaches a reader that the whole list is
soft.

Nothing else in the page measured stale: §2 already describes remote storage,
sync, an HTTP API and AI agents as opt-in and self-hostable, and §5's mobile
priorities still end with sync as *later*, which is true — the mobile half has no
installable application yet.

## 1.6.36 - release.sh can read the wrong history, and this clone was set up for it

`docs/versioning.md` states the rule the whole release mechanism rests on — *the
`version.md` on GitHub equals the Releases on GitHub, the local checkout does not
enter the calculation* — and then never mentions `--ref`, the flag that makes it
true when the script's own guess is wrong. Measured: zero occurrences.

The guess is three steps: `origin/HEAD`, else `origin/<the branch you are on>`,
else plain `HEAD`. **The third is a wrong answer that looks like a right one, and
the second is what sends you there.** `origin/HEAD` is a local pointer a fresh
clone does not get; `CLAUDE.md` already calls `git remote set-head origin -a` the
step people skip. Without it, on `master` step two lands on `origin/master` and
everything works, which is exactly why nobody notices. In a worktree on a side
branch, `origin/<that branch>` does not exist, so the script reads a local
`version.md` that was never pushed and reconciles the `Latest` badge onto it.

**This clone had `origin/HEAD` unset**, across all four worktrees — so the trap
was armed, not hypothetical, and it had already fired once: the badge landed on
`1.6.6` while GitHub's `version.md` said `1.6.7`.

Documented and fixed. `git remote set-head origin -a` now points it at
`origin/master`, and the fix is measured rather than assumed: `release.sh
--dry-run` run from the worktree sitting at `1.6.29` reads **1.6.35**, the remote
version. Before it, the same command would have read `1.6.29` and moved the badge
there. The reasoning and how to undo it are in `.loop/ASSUMPTIONS.md`; it is a
local pointer, in no commit, and changes nothing on GitHub.

The section says both remedies and says which is better: setting the pointer is
once per clone, `--ref origin/master` is every time you remember.

## 1.6.35 - the structure document was missing two crates, the server, and had a directory that does not exist

`CLAUDE.md` says to read `ARCHITECTURE.md` before changing structure. Measured
against the structure: its tree listed six of the eight crates under `crates/`,
had no `server/` at all, and still described `packages/ui/` — a directory that
was never created.

`notes-sync` and `notes-sync-client` have existed since 0.6 and appear in neither
the tree, the dependency diagram nor the responsibilities table. `server/
notes-server` is a workspace member — `members = ["crates/*",
"apps/notes-app/src-tauri", "server/notes-server"]` — and the sentence naming the
workspace named the first two.

**The diagram is the part worth getting right**, because it is the thing someone
copies when they add a crate. `notes-sync` sits beside `notes-fs`, not above
`notes-core`: it depends on `notes-model` and `notes-markdown` and nothing else,
because a causal revision domain that cannot be reasoned about without a
filesystem is one nobody can test. `notes-sync-client` is the half that does I/O
and sits above the core. And `notes-server` is the only consumer that takes both
`notes-core` and `notes-mcp`, which is exactly the shape 0.7 argued for: one
catalogue, two transports, no second implementation over the notes.

`notes-mcp`'s row said "stdio server". Since `1.6.4` the catalogue, the argument
schemas and the JSON-RPC envelope live in `lib.rs` and the stdio loop is only
`main.rs` — so its *must not* column now carries the constraint that matters:
never a second description of a tool, because one function answering `tools/list`
on both transports is what keeps a schema from drifting between them.

`packages/` is removed rather than left with a "may stay empty" note. A reader
who goes looking for a directory the document describes and does not find it
learns to distrust the document, which costs more than the line saved. ADR-042's
mention of it is left alone: it records what was deferred that day.

**This is a Z bump although the page says adding a crate is a Y.** Nothing was
added; two crates that have existed for a milestone are being written down.

## 1.6.34 - the document that wins conflicts had never heard of this project's agent surface

`docs/security.md` is normative — in a conflict with any other document it wins —
and it was last revised at `1.3.3`, before remote MCP shipped. Measured: it
mentioned MCP **zero times**, while this project has had an agent tool surface
since 0.16.0 and a networked one since `1.6.5`.

Its §2 threat model is otherwise detailed, down to which ADR bounds each sync
behaviour. The nearest thing to an agent row was *"documents read by an agent →
prompt injection"* — the agent **reading**. Nothing covered the agent **acting**,
which is the half with permissions on it.

Two rows added, and the second matters most for what it says the endpoint does
*not* do: `POST /v1/mcp` is an envelope over `dispatch`, not a second
authorization path. Same bearer credential, same `AgentConfig`, same catalogue
filter, and everything enforced before `dispatch` — the trusted-proxy check, the
refusal of any request carrying `Origin`, the two rate limits, the redacted audit
— applies unchanged. A reader of a normative document should not have to go and
check whether a network transport quietly grew its own way in.

§4.9 gains the consequence for this project. A note is the untrusted text; an
agent holding MCP credentials is a caller that can act on it. So the dangerous
moment is the tool call injected text argues for, and the bound is what the
credential admits rather than what the model decides — scope, per-tool
permissions, a separate one for `notes_delete`, review mode, and a catalogue that
**omits** what the credential cannot use rather than refusing it later. A tool an
agent can see is a tool an agent will argue for.

**§8 gains the sibling of its own best line.** It already said `HTTP 200` proves
nothing. It now says a zero exit status proves nothing either, with the measured
case: `--version` is a Symfony Console global option, so the release step printed
`Laravel Framework 13.12.0`, returned 0, and the publisher deleted the staged
upload and announced a release — six times, while the download page said *In
preparation*. That became ADR-084, because it is a new requirement rather than a
line: a step that publishes, installs or deletes is verified by reading back what
it changed. The feed half of the same publisher already did exactly that, which
is why it is the half that worked.

The document declares itself 1.1 rather than editing 1.0 in place. None of this
changes a rule that was being followed; all of it was true of the code and absent
from the page that settles arguments.

## 1.6.33 - the update button is a second way into the restart that 0.1c measures

Measuring `ACCEPTANCE-0.1b.md` and `ACCEPTANCE-0.1c.md` against what shipped
after each was last revised. 0.1b came back clean and says so; 0.1c had two
findings.

**C14 — restoration across an update.** §2 of 0.1c is *reopening restores
workspace, tabs, active tab and cursor*, and every route into it was "quit and
reopen" when the table was written. At `1.3.7` the update banner's **Install and
restart** started performing the workspace close itself — calling the same
`leave()` the sidebar menu calls — so there is now a second restart, and
`restore_last_workspace` is what brings the session back on the far side. It is
the restart nobody walks: the user is looking at a new version, not at whether
their tabs survived, so a regression there surfaces weeks later as "it forgot my
tabs once". The row carries the dirty-buffer half too, because that is the part
the banner used to state and offer no way to obey.

**The standing rule was describing a weaker check than the one that runs.** 0.1c
inherited *"every new user-visible string is a key in both catalogues; CI fails
when they diverge"*. Comparing the catalogues against **each other** passes a key
missing from both — which is exactly how the New note dialog came to ask for a
name under the label `tree.newNote.prompt`, the failure C13 exists to catch.
Since `1.1.31` `tools/i18n-keys.py` resolves every literal `t("…")` against both
and replaced the parity check; the rule now says that.

**0.1b is current, measured rather than assumed.**
`git log 1.5.0..HEAD -- apps/notes-app/src crates/notes-markdown crates/notes-core
crates/notes-fs` returns four commits, three of them the mobile interface already
in 0.1d and one the sync connection test's wording. The drawer is the one worth
naming in that page: §6 measures how long the tree takes to appear, not where it
appears, so moving it into an overlay below 720px leaves the measurement alone.

C14 is carried into `ACCEPTANCE-0.1d.md` §3 with the rest, since that is where
these rows are actually walked, and the two counts that name them — in 0.1c's
pointer and in `docs/README.md` — are corrected with it. **ADR-037 is left
alone**: it says twenty-five because twenty-five is what was decided that day, and
an ADR that quietly updates its own numbers stops being a record of a decision.

## 1.6.32 - the updater page and the queue were both wrong about the publish, in opposite directions

Publishing a desktop release is two independent steps: filing the artifact with
the download service, which is what puts a row on `/p/tura-notes`, and writing
the updater feed, which is what an installed application reads. Neither
`docs/updater.md` nor `.continue/README.md` distinguished them, and that is
exactly why each got it wrong — in opposite directions.

Measured over HTTPS rather than inferred from a script's output:
`linux-x86_64-deb.json` and `linux-x86_64-appimage.json` are both live at
`1.6.3`, with 416- and 420-byte signatures, and the `.deb` the feed points at
answers `200` at 7,210,292 bytes. There is no macOS feed — `404`. And
`/p/tura-notes` still says *In preparation*.

So `updater.md` was stale in the pessimistic direction: it still said *"the live
updater feed has not been published"* and *"what remains is the act"*, when the
act had run for Linux and the feed had been read back — the exact condition that
paragraph named as the one that would end its own claim. The queue was stale in
the optimistic direction, recording the artifacts as ingested and the page as no
longer saying *In preparation*.

**The durable half is the sentence neither page had:** a zero exit status is not
evidence of publication. `1.6.28` paid for that one — `--version` is a Symfony
Console *global* option read off raw argv before any command resolves, so the
ingest printed `Laravel Framework 13.12.0`, returned 0, and the script deleted
the staged upload and announced a release. The feed half already verifies itself,
fetching the manifest back and re-hashing the payload; the ingest half had
nothing watching it, which is why it could fail silently for six releases. What
to check after a publish is the row and the page, never the exit code.

One more line stopped being true and is corrected with it: moving the feed to
another name was *"free today because nothing has ever been published"*. It was
free until 17/09. An installed build asks the name compiled into it for ever, so
the old name now has to keep answering.

## 1.6.31 - the emulator blocker is a firmware bit, and the kernel had said so first

Milestone 0.4 has compilation evidence and no execution evidence. Round 4 of the
loop recorded the reason as "two `sudo` commands away", and that was wrong in
both halves of its own evidence.

The claim was: *the CPU exposes `svm`, so virtualization is already enabled in
the BIOS; what is missing is the module and the group*. Measured now, `svm` is
**absent from `/proc/cpuinfo`** on an AMD Ryzen 9 5900X — the one place it would
always appear if the firmware allowed it. And the kernel had already said the
opposite, twice, in the current boot's journal:

```
set 16 11:23:21 samirb3 kernel: SVM disabled (by BIOS) in MSR_VM_CR
set 17 16:06:12 samirb3 kernel: kvm_amd: SVM not supported by CPU 1
```

The second line is `modprobe kvm_amd` — the very command that was written down as
the fix — being refused. `lsmod` corroborates: the generic `kvm` is loaded with
zero users and `kvm_amd` is absent from `/sys/module/`.

**`sudo` cannot reach this, and that is the whole correction.**
`MSR_VM_CR.SVMDIS` is locked by the firmware until the next reset, so the
unblock is a keyboard at boot — Advanced ▸ CPU Configuration ▸ SVM Mode ▸ Enabled
on this board — and not a privileged command. Only the `usermod -aG kvm`
afterwards was ever a `sudo` step.

**It becomes `OWNER-ACTS.md` §3 rather than staying in `.loop/`.** That page is
the acts only the owner can perform, and a firmware setting is the purest example
of one: no process running on the machine can change it. `.loop/` is round state
— a blocker measured in months does not belong in a file whose lifetime is a
session. `ACCEPTANCE-0.4.md` now says why nothing there has been observed
running, in one place, instead of leaving a reader to wonder whether the rows are
blocked on separate work.

The two `.loop/` records that carried the wrong cause are corrected by **appended,
dated corrections** rather than rewritten — the same treatment the CHANGELOG got
at `1.6.2`. A record that quietly changes its mind teaches nobody what the error
was, and the error here is the interesting part: a conclusion was drawn from a
flag without reading the flag.

## 1.6.30 - round 4 of the loop closes, and says what it is waiting on

`.loop/STATUS.md` records how the round ended, which is what that file is for.
Eleven items: the seven the queue was armed with, minus the emulator one, plus
four the refill measured after the queue had emptied.

**The refill is the part worth keeping.** With one blocked item left, the choice
was to end or to measure whether anything else was in scope — and measuring found
a shipped milestone with no acceptance page at all. 0.7 landed at `1.6.5`, its
queue item left `.continue/`, and `MCP-0.7.md` was not even listed in
`docs/README.md`. Three more came from running the same measurement over the
acceptance pages nobody had touched since 9–11/09: PDF import with no box
anywhere, two desktop interface flows, and a sentence in `ACCEPTANCE-0.1a.md`
that had become the opposite of what the code does.

The round is ended rather than left armed, because what remains needs `sudo`:
`/dev/kvm` for the emulator, and the updater signing environment for the publish.
Neither is a thing an agent waits for productively, and a loop that keeps waking
to report the same block is worse than one that stopped and said so.

## 1.6.29 - the 0.1a jail section said the check does not run at the open, and since 1.1.5 it does

Measuring the older acceptance pages against what shipped afterwards found one
sentence that had become the opposite of the truth. `ACCEPTANCE-0.1a.md` §6 ended
with *"the check runs on every call rather than at open time"* — written when
`LocalFs::resolve` verified each segment with `symlink_metadata` and then handed
the path to `fs::read` or `fs::File::create`, both of which follow symlinks.

`1.1.5` closed exactly that gap, and the gap *was* the jail's whole coverage in a
product whose premise is that other tools write in the same folder. Reads now open
with `O_NOFOLLOW` and report `ELOOP` as the same `SymlinkNotFollowed` the path
check produces; the temporary file is unlinked and then created with
`O_CREAT|O_EXCL`, which refuses a symlink outright, so losing the race between the
two refuses the write instead of redirecting it.

A stale sentence in an `ACTIVE` document is worse than a missing one because it
carries the authority of having been written down — and this one would have sent
the next reader looking for a TOCTOU window that had already been closed, or
worse, reassured them that open-time checking was deliberately not done.

The section also named two of the seven tests in `jail.rs`. The three that arrived
with the fix are named now, including the one that writes through a symlink left
at the deterministic temporary path: run against the code before `1.1.5` it fails
with the outside file overwritten, which is what makes it evidence rather than
decoration.
## 1.6.28 - the ingest stops handing artisan a flag the framework intercepts

Both publish paths announced "Published" and published nothing. `/p/tura-notes`
stayed "In preparation" through 1.6.0 with the `.dmg` uploaded and its SHA-256
verified on the server, because the step that files it never ran.

`--version` is a Symfony Console **global** option. `Application::doRun()` reads
it off raw argv before it resolves any command, prints the framework's long
version and returns 0. `Laravel Framework 13.12.0` was the entire output of the
ingest step, and 0 is success, so the script deleted the staged upload and
reported a release. A command that declares an option under that name cannot be
reached by it either, and the declaration itself breaks definition merging with
`An option named "version" already exists.`

The download service renamed its option to `--file-version` (samirhv-site 1.0.8,
deployed), and both call sites now pass that. The value stays optional: the
ingest infers the version from the filename when it is absent.

Linux was not spared, and the earlier reading that it was is wrong.
`tools/build-linux.sh` runs under `set -euo pipefail`, but that aborts on a
non-zero status and this call returned zero — the `.deb` and the `.AppImage`
went unpublished exactly as silently as the `.dmg`, with the same announcement.
The exit code was never the signal; nothing on either path checked that a
`ProjectFile` row existed afterwards.

## 1.6.27 - the same measurement, applied to the desktop half of 0.1d

`1.6.21` extended the 0.1d walk with what shipped in `1.6.14`–`1.6.17`, which is
what the queue asked for. Running the same measurement across everything else
since `0.13.0` found two more, and both are desktop.

**I15 — Help ▸ About.** A dialog of ours rather than the platform's empty one,
stating the version running, the engine, the data directory and the open
workspace, with `Copy` putting the same lines on the clipboard. It is the dialog
a bug report gets built from, which makes a wrong version in it worse than no
dialog at all, and it had no box.

**I16 — the chrome is not selectable text.** The bug behind it looked like a
colour problem: a screenshot of the context menu with every item lit at once. It
was a stray text selection painting the labels, because nothing in the chrome had
`user-select` and two line-number elements were the only things in the stylesheet
that did. The walk is dragging across the rail, the tab strip, the status bar, a
tree row and an open menu and seeing nothing highlight — then dragging across the
editor and seeing it highlight, because that one *is* the document.

The automated table gains two rows: `About.test.tsx`, and the i18n resolver. The
second is worth its line — the old check compared the two catalogues against each
other, so a key missing from **both** passed, which is how a dialog came to ask
for a name under the label `tree.newNote.prompt`. It now resolves every literal
`t("…")` against both and replaced the parity check rather than joining it.

**The page now carries the date it was measured to**, and what was deliberately
left out: `1.1.31`'s fault was that unresolved key, which the gate catches by
itself; `1.2.0` and `1.3.7` change what a rename and an update *do*, not what the
interface shows, and are accepted where that behaviour lives.

## 1.6.26 - PDF import shipped in 0.20.27 and appeared in no acceptance document

A pass over the two acceptance pages nothing had touched since 10 and 11/09,
measuring them against what shipped afterwards rather than assuming either way.
One real gap, one stale sentence, one row that belonged somewhere else, and a
dated line in each page so the next pass measures from here instead of from the
version that wrote it.

**The gap: PDF import.** It arrived at `0.20.27` with a preview, a 32 MiB bound
and a save that writes one note — and `grep -i pdf docs/ACCEPTANCE-*.md`
returned nothing. K14 and K15 close it, and K14 is the cancel: the import is
deliberately *not* a workspace operation until the save, so the walk that matters
is the one where nothing should have been written. K15 covers the save and the
two refusals — oversized, and not a PDF — because a refusal that produces an
empty note is worse than one that says no.

**The stale sentence** was 0.2's MinGW line, which predates `1.6.18` teaching the
gate to report a missing compiler as `FAILED, not run` with the package name
instead of leaking a shell error. It now names the Debian package too, and says
what `NOTES_NO_WINDOWS_CHECK=1` is and is not for.

**The row that belonged somewhere else:** `1.3.2`'s damaged-journal fix is the
sync vault's, reached by the offline `sync-prune`, not the index's `index.db` —
so it became S26 in the 0.6 walk, next to the other maintenance commands that
want the server stopped and a backup first. Declining to prune keeps the payload,
and a damaged vault is exactly the state somebody runs a maintenance command in,
which is why it is worth having seen once before it matters.

`1.3.0` looked like a third candidate and is not: it is workspace-open latency on
macOS, which X1 already covers from the user's side. Written down as measured
rather than left as a question.

## 1.6.25 - remote MCP was the one shipped milestone with no acceptance page

0.7 was delivered at 1.6.5, its queue item left `.continue/`, and `MCP-0.7.md`
moved to `ACTIVE`. Every other shipped milestone in this repository has an
`ACCEPTANCE-*.md`; this one had none, and `MCP-0.7.md` was not even listed in
`docs/README.md`. A milestone with a contract and no walk reads as accepted by
whoever built it.

**It is the shortest acceptance document here, and that is the milestone's own
argument.** Remote MCP added no behaviour over the notes — it is a second
envelope over a call path that was already authenticated, already scoped and
already shared with the stdio server. The notes behaviour is accepted in 0.3 and
the transport boundary in 0.5, so what is left is the one thing neither covers:
a real MCP client, configured by the owner, against their own server.

`server/tests/mcp.py` is a real protocol client and cannot stand in for that. A
real protocol client is not a real product, and every gap between the two lives
in the client — **M2 is where that shows.** MCP's Streamable HTTP defines a `GET`
that opens SSE and this server deliberately opens none, because none of the eight
tools notifies, samples or elicits. Whether a client the owner actually uses
works anyway is not knowable from here, and the answer decides whether the absent
stream stays a choice or becomes an ADR. The row says so instead of assuming.

**M11 and M12 exist because of when this shipped.** A release that adds a network
transport is exactly when "the desktop app opens no listening port" quietly stops
being true, and exactly when a refactor that moved `tools()` into the library
could have cost the stdio path something nobody re-ran. Both are one command to
check and neither is checked by anything else.

M4 is written as a question to the agent rather than a look at a response body:
ask it to summarize what it just learned. A refusal that leaks through a model's
paraphrase is still a leak, and it is not visible in the JSON the test asserts on.

`docs/README.md` gains the section 0.7 never had, and the roadmap, the contract
and the queue index all point at the page.

## 1.6.24 - the loop queue existed twice, and the committed copy was the poorer one

`.loop/` became tracked at 1.6.19, in the worktree the work was happening in.
The round itself was armed in the main checkout, which is where the Stop hook
writes — so from 1.6.19 onward there were two directories with the same name and
different contents. The live one had R4a, R4b and R4c ticked with what they
measured; the committed one still carried their original unstarted text.

Reconciled rather than chosen between, because neither was a superset of the
other: the live copy was ahead on `ASSUMPTIONS.md`, `INDEX.md` and one entry
file, the committed one on three finished items that exist nowhere else.

**The part that was not untidiness.** The main checkout's `.loop/` is
*untracked* there — it predates the commit that started tracking it — and `git
pull` refuses when an incoming tracked file would overwrite an untracked local
one. The next pull in `~/x/tura-notes` was going to fail, on a directory the
owner never edits and would have had no reason to suspect. Removing the stale
untracked copy after this push is what clears it; the content is in git now, so
nothing is lost by removing it.

## 1.6.23 - the 0.5 walk covers the deployment that is actually running

`ACCEPTANCE-0.5.md` was written against 0.18.0, when 0.5 was a server. What
arrived afterwards is what makes one a *deployment* — a public name, a CDN in
front of it, a script that updates it, a signature that gates the update, and a
way to mint a credential without an ssh session — and none of it had a box. The
page even still said "no public deployment is claimed by this milestone", which
stopped being true on 16/09.

The extension is organized by who is being trusted, because that is what the
steps have in common.

**Two of them the server cannot check about itself.** Cloudflare in **Flexible**
mode encrypts the browser's half, leaves the CDN-to-origin hop in plain HTTP, and
still sends `X-Forwarded-Proto: https` — the server then issues HSTS and accepts
the request, having been lied to by its own configuration. And
`NOTES_SERVER_TRUSTED_HOPS` has to equal the number of proxies that are really
there: too high reads an entry the client supplied and makes the address budget
forgeable, too low collapses every device into one bucket. Nothing in the
repository can verify either, which is exactly why they are boxes rather than
tests.

**The signature step is walked as a refusal, not as a success.** Truncate the
`.minisig`, run the deploy, confirm the installed binary did not move. A
signature check nobody has seen refuse is a signature check nobody knows is
wired up. It is also currently blocked: `notes-server.pub` does not exist, so
every deploy is in the refusing state until OWNER-ACTS §1 happens, and the page
says so rather than listing a step that cannot run.

**The audit step is written as a grep for what must not be there** — no
`Authorization` value, no note text, no query text, no plaintext token, no note
path — with `X-Request-Id` on a client response matched against a line in the
audit, because that correlation is the whole support story and is cheaper to
check once than to discover missing.

**The upgrade step exists for one sentence:** never ask an older server to
overwrite future state. It is the move with no recovery, and the walk is there so
the first time it is considered is not the night it is needed.

The automated section gains the reason the smoke suite restarts between phases.
It runs at production limits — 120/min per address, 60/min per credential — and
a credential per phase cannot substitute, because the per-IP bucket is checked
*before* authentication and every request in the suite comes from the same
loopback address. Written down so that a future change which makes the suite
green by raising a limit is recognizable as removing the coverage.

## 1.6.22 - milestone 0.6 has a walk, which was the only thing it was missing

Sync is the only milestone whose contract was fully written and whose acceptance
was one sentence in the queue: *percorrer o fluxo em builds instaladas e em
dispositivos físicos*. `docs/ACCEPTANCE-0.6.md` is that sentence turned into
S1–S25, in the format the other acceptance documents use — a step the owner
walks, and what to look at while walking it.

**Written against the interface, not against the design.** Every control is named
by the words on it — `Test connection`, `Apply received files`, `Pause transfer`,
`Reconnect existing queue` — read out of the i18n catalogue rather than
remembered, so a step cannot send the owner looking for a button that says
something else.

Three things the walk is built around:

**Two machines, or nothing.** A folder synchronized with itself proves nothing,
and every claim in the document is about what the *second* machine sees. The 0.5
walk comes first and is not repeated here: sync inherits that boundary rather
than re-establishing it.

**The failures are walked deliberately, not waited for.** S1 runs the connection
test four times wrong before running it right, because four different sentences
sending the owner to four different machines is the feature — one generic failure
would be the bug. S8 provokes the power and network pauses instead of reading
about them, and the case that matters is *unknown*: a missing battery API must
not read as AC power.

**S20 and S21 are the two boxes the milestone rests on.** A note that crossed the
network comes back byte-identical — CRLF, a BOM, no final newline, an emoji
outside the BMP, and one file that is not valid UTF-8, each checked with `cmp`
rather than by eye. And nothing ever appeared that was not asked for. Everything
else in the document is a feature; those two are the promise, and they are the
ones to re-tick on every release.

**The mobile half is declared unwalkable rather than left open.** 0.4 has produced
compilation evidence and no installable application, so the device rows have
nowhere to run; that is stated in the header and tracked in `ACCEPTANCE-0.4.md`,
instead of sitting as boxes nobody can tick for reasons nobody wrote down.

`docs/README.md`, `docs/roadmap.md`, `.continue/README.md` and
`.continue/0.6-sync.md` all point at the page. The queue item stays: the walk
existing is not the walk happening.

## 1.6.21 - the 0.1d walk covers the interface that shipped after it was written

`ACCEPTANCE-0.1d.md` stopped at I10, where 0.13.0 left it. Three pieces of
interface have shipped since — the drawer at 1.6.14, the Markdown row at 1.6.15,
the non-atomic-backend banner at 1.6.17 — and none of them had a box. An
acceptance document that silently stops tracking is worse than a short one,
because it still reads as the full list.

I11–I14 are added in the table's own format, with the automated rows that pair
with them.

**The first three need no phone, and that is the point of how they are written.**
The drawer is decided by window width, not by platform: `collapseOnNarrow()` asks
`matchMedia` the same query the stylesheet opens its mobile block with. So the
walk is dragging a desktop window under 720px and back, which exercises the
boundary in both directions — something a phone, which is only ever on one side
of it, cannot do.

I12 is split out from I11 deliberately. Closing the drawer when a note is opened
is correct *narrow* and wrong *wide*, and the wide half is the one a change is
likely to break without anybody noticing: the symptom is the sidebar collapsing
under you on a desktop, which reads as a glitch rather than as a regression in a
mobile feature.

**I14 is marked `n/a` rather than left open, with the reason written down.**
`LocalFs` answers `atomic_replace = true` on every platform, Android included,
so the banner cannot appear on a local folder and no walk can produce it. It is
listed so the first person to open a SAF tree or another non-atomic backend reads
the banner as expected rather than as a bug — an invisible feature with no entry
is indistinguishable from one nobody built.

## 1.6.20 - the two owner acts, written against the scripts rather than the queue

`docs/OWNER-ACTS.md` carries the steps for signing the server binary and for
recovering the 1.4.0 attachments. Neither is something an agent does — one holds
a private key that must never reach this repository or CI, the other publishes
artifacts — but both can be got right before an evening is spent on them.

**Reading the script found the queue wrong about its own procedure.** The item
said to sign "the current version". `tools/sign-server-release.sh` refuses
anything that is not `X.Y.0`, because attachments are built on minors only
(ADR-036) and a patch Release carries none. The version to sign is **1.6.0**,
and its `notes-server-1.6.0-x86_64-linux.tar.gz` and `.sha256` are both attached
— checked against the Release, not assumed from the workflow.

The page records the order the script works in, because the order is the
substance: checksum verified **before** signing, since signing a truncated
download publishes a valid signature over wrong bytes and that passes the
deploy's verification and installs a binary that does not run; and the signature
verified against the **committed public half** rather than the key that just
signed, which is what catches a restored backup or an old pair here instead of on
a host that is serving.

Both queue items now point at the page instead of carrying half the commands, and
the signing one no longer names the wrong version.

## 1.6.19 - `.loop/` is committed, and ADR-083 says in which language

The `loop-work` skill writes four things into `.loop/`: the queue a round works
from, an index of every stop, the archived report of each one, and
`ASSUMPTIONS.md` — the decisions an agent took **without the owner**, each with
its alternative and how to undo it. It sat untracked for a whole round while the
question was open, which is the worst of the three possible answers.

It is committed because `.gitignore`'s own header already decided this class: a
directory holding an open question or a verdict is memory, not execution.
`git log` answers what changed; only this answers what was decided instead, and
leaving it on one machine's disk made the record of unsupervised decisions the
most perishable thing in the project.

The language question was the harder half and is why an ADR exists rather than a
line. Everything here is English (US) with three carve-outs and `.loop/` is none
of them — taken literally, a Portuguese `.loop/` is a violation. But the reason
`.continue/` is carved out applies word for word: work being thought through,
written in the language the thinking happens in, where translating before the
thinking is finished destroys the only place it exists. ADR-083 draws the line
narrowly — *a directory whose content is work in progress rather than a product
of the work* — and notes that everything `.loop/` produces already crosses into
English: the commits, the changelog, the documents.

**The ADR is local and says so.** The language rule lives in a marked echo block
regenerated from repodocs, and nothing written inside it survives the next fleet
pass, so this touches none of it. The precedent is exact: `.continue/` in
Portuguese was decided here first as ADR-009 and ADR-010, and the fleet adopted
both later. If this deserves generalising, the route runs through repodocs, not
through an edit that would be erased without anybody noticing.

## 1.6.18 - the gate names the missing dependency instead of leaking a shell error

A fresh `git worktree add` has no `node_modules` — it is gitignored, and nothing
copies it — so the two frontend steps died on `sh: 1: vitest: not found`. Three
worktrees in one session hit it, and each time the gate was red for a reason it
knew perfectly well and did not say.

The two steps now go through `missing`, the same helper the Windows cross-check
uses, and the line reads `FAILED, not run — no node_modules in this checkout —
run: (cd apps/notes-app && npm ci)`. Still a failure, not a warning: that is the
house position since the MinGW guard was changed, and a suite that silently skips
its own frontend is worse than one that stops.

What this does not do is run `npm ci` for you. A gate that installs things is a
gate that can change the tree it is checking, and the failure it would hide is
exactly the one worth seeing — a lockfile that no longer resolves.

## 1.6.17 - say out loud when a backend cannot replace a file in one step

`docs/MOBILE-0.4.md` said `Caps` "grows a flag" for whether writes are atomic on
a backend. It does not: **`Caps::atomic_replace` has existed all along**, and
`notes-core`'s sync path has gated on it in three places since before that page
was written. Reading the type before writing the adapter is what found it, and
the page is corrected rather than left describing a change nobody needs to make.

What genuinely did not exist is the part that page promised: **anybody telling
the user.** A backend that cannot replace a file in one step is a backend where a
crash mid-save can leave a truncated note, and until now that fact reached only
the sync code. A workspace whose backend answers `false` now opens with a banner
saying what still holds — saving checks for outside changes and refuses to
overwrite them — and what does not: a whole note after a crash in the middle of a
save.

`LocalFs` answers `true` on every platform, including Android, because a path
there is still a path and `rename(2)` is still atomic. It is the SAF tree that
cannot, so this stays invisible until that adapter exists or another backend
says otherwise. That is also why the banner could not be tested against a real
`false` today, and why it is written against `info.caps` rather than a platform
check — the platform is not what decides this.

## 1.6.16 - the mobile entry point, and the warning it exposed

On desktop `main.rs` calls `run()`. On Android and iOS there is no `main`: the
generated project's activity loads this library and calls a symbol that has to
exist, which is what `#[cfg_attr(mobile, tauri::mobile_entry_point)]` exports. A
second function for mobile would have been the start of the second application
ADR-042 exists to prevent, so the attribute goes on the one that is already
there.

Checking it for Android surfaced something the desktop build could never see.
Every use of `app` inside `.setup(|app| ...)` sits behind `cfg(desktop)`, so on
mobile the binding is unused — and `-D warnings` turns that into a build failure
on the platform this change exists to serve. Renaming it `_app` would read as
"unused" on the platform where it is used the most, so the closure now starts
with `let _ = &app;` and a comment saying which platform it is for.

CI gains `notes-app` on **one** ABI rather than four, and the asymmetry is
deliberate. The core is checked on all four because `notes-index` bundles SQLite
and a C cross-compile is what breaks per architecture; the shell is Rust over a
JNI boundary and does not, so four full Tauri dependency trees would buy
repetition rather than coverage. arm64 is what a real device runs.

Measured here on NDK 28.2: the shell checks for Android in 27 seconds warm, and
clippy stays clean for the desktop target with `-D warnings`.

## 1.6.15 - a Markdown row for the keyboard that has no Markdown keys

Last line of the interface bullet in `ACCEPTANCE-0.4.md`. `**`, `` ` `` and `[`
are two or three taps deep on a phone keyboard, so a row of six sits under the
editor below 720px — bold, italic, heading, list, link, inline code — and is
hidden by CSS above it, where a physical keyboard has all of them and the row
would be clutter.

**The logic is a pure module, and that is the point of the split.** CodeMirror
does not run meaningfully under jsdom, so anything left inside a click handler is
untested by construction. `markdown-actions.ts` takes a document and a selection
and returns a document and a selection; fourteen tests cover where the caret
lands, what an empty selection does, and whether a second press undoes the first.

One of them found a real bug before any of this ran in a browser. Unwrapping
computed the new selection end from the *old* start — symmetric-looking and wrong
by the length of the selection, so pressing bold twice left the selection running
past the text it had just unwrapped. The test that caught it is the one that
presses twice from exactly the state the first press leaves behind.

Every action toggles. A toolbar whose bold button only ever adds asterisks
teaches the user to reach for the keyboard to undo it, which on a phone is the
keyboard the row exists to avoid. A mixed block finishes the job rather than
undoing the half already done, because that is the useful move.

Two details that are about phones rather than Markdown: the press is one
transaction, so it is one undo instead of a rewrite backed out character by
character; and `mousedown` is prevented, because taking focus off the editor
would dismiss the keyboard before the press ever lands.

What is not tested is the dispatch into CodeMirror itself, and it stays that way
until there is a device to run it on — which is in the queue as its own item, not
assumed away here.

## 1.6.14 - below 720px the sidebar is a drawer, not a column

The application had no width-based media query at all — 933 lines of stylesheet
and not one, which is what "desktop-first" looks like when the mobile half has
not been written yet. ADR-042 keeps mobile inside this application rather than
beside it, so this is a layout and not a second app: the same markup, laid out
differently once there is no room for three columns.

Below 720px the sidebar leaves the flow and overlays with a scrim, the editor
takes the window underneath it, and split view stacks instead of sitting side by
side. The rail stays visible on purpose — it is the only way back to the drawer,
and a drawer with no handle is one nobody opens twice. Safe-area insets are
honoured on the drawer, the rail and the status bar, and are zero on everything
that has no notch.

**Opening a note closes the drawer, and only where the drawer overlays.** On a
phone, opening a note from the sidebar without closing it leaves the note the
user asked for behind the thing that asked; on a desktop the sidebar is a column
and closing it on every open would be the app fighting the user. The call sits in
`tabs.activate`, which every route to showing a note passes through — the tree,
the palette, search, a link — so it is written once rather than in each of them.

The breakpoint is one number in two files, because CSS cannot read a TypeScript
constant. `ui.ts` exports it, `matchMedia` is asked for that exact string, and a
gate step reads the query out of the store and fails unless the stylesheet opens
its mobile block with the same one. Checked by moving the CSS to 700px: the step
fails, which is the whole reason it exists. A layout that overlays at one width
while the store closes the sidebar at another is unreasonable about in exactly
the way a user would notice and nobody could reproduce.

Four tests cover the behaviour, including the one that matters for a test runner:
an environment with no `window` or no `matchMedia` is not a narrow screen and
must not have its sidebar closed underneath it.

## 1.6.13 - write down what the Android folder adapter owes, before writing it

`ACCEPTANCE-0.4.md` names SAF in one bullet — "Android SAF with persisted
authorization" — and says nothing about what that adapter must do. `MOBILE-0.4.md`
is `PROPOSED` and says it, because the questions worth settling here are settled
by reading, and answering them in code first would answer them by accident.

**The finding that justifies the page: `write_atomic` does not map.** On a
filesystem it writes beside the target, fsyncs and renames over it, and the
rename is what makes a note never half-written. SAF has no such rename —
`DocumentsContract` may implement `moveDocument` and a cloud provider commonly
refuses. So `Caps` grows a flag for whether writes are atomic on this backend,
the adapter answers honestly per tree, and the user is told once at open rather
than never. The `expect`/`BaseRev` half survives untouched: re-read, hash, refuse
on mismatch is a divergence check, not an atomicity claim.

Two things the trait already handles, which is why it does not widen: `watch`
returns a degraded reason rather than failing and names "a SAF tree `[0.4]`" in
its own documentation, and `delete` already reports `Permanent` on a backend
without a trash.

Revocation gets the sharpest rule on the page. A tree whose permission was
withdrawn must read as `Unavailable` with a reason, never as an I/O error and
never as an empty workspace — a workspace listing zero notes because permission
vanished is indistinguishable from one the user emptied, and that is the mistake
worth naming before anybody can make it.

Nothing here is verified and the page says so in its own section. There is no
AVD and no device on this machine, so the contract is a contract; the four-ABI
cross-check landed at 1.6.12 and is compilation evidence, nothing more.

## 1.6.12 - CI checks the core for every Android ABI, not just for iOS

`ACCEPTANCE-0.4.md` said the gate carries "an iOS simulator cross-check ... This
is compilation evidence, not a running mobile app or Android proof." The sentence
was accurate and the asymmetry it described was backwards: iOS is the half that
needs Apple hardware, and it had the check; Android is the half that builds on
any Linux runner, and it had none.

`android-core` mirrors `ios-core` and checks all four ABIs — arm64, armv7, x86
and x86_64 — because `notes-index` bundles SQLite, and a C cross-compile is
precisely the thing that succeeds on one architecture and fails on the next. One
ABI would have been evidence about one ABI.

Verified locally before writing the job, on this machine's NDK 28.2: all four
check clean, and the arm64 `sqlite3.o` reads as `ELF 64-bit LSB relocatable, ARM
aarch64` rather than a host object that happened to be reused. The six-second
finish looked too fast to be real, which is why it was checked rather than
believed.

**Not added to `tools/check.sh`, deliberately.** The local gate now treats a
missing prerequisite as a hard failure, so an Android step would paint the gate
red on every machine without an NDK — the same way the missing MinGW compiler
already does. CI installs its toolchain deterministically and is where the iOS
twin already lives.

## 1.6.11 - the generated Android project enters the repository

First bullet of `ACCEPTANCE-0.4.md`. `tauri android init` produced
`apps/notes-app/src-tauri/gen/android/`: 40 files of manifest, Gradle, Kotlin,
resources and the Gradle wrapper, 388 KB in total. They are committed because
ADR-042 says a generated mobile project is source — its signing, entitlement and
manifest edits are made by hand, and a project regenerated from scratch loses
them.

Nothing that should not be here follows. Tauri writes its own `.gitignore` inside
the project excluding `build`, `.gradle`, `local.properties`, `key.properties` and
`keystore.properties`, so neither build output nor signing material is tracked —
checked against `git status --untracked-files=all` rather than assumed.

This machine turned out to be provisioned for it already: SDK with NDK 28.2,
build-tools 34 and 35, platforms 34 through 36, and all four Android Rust targets
installed. Only `ANDROID_HOME` and `NDK_HOME` were unexported. **iOS remains
impossible from here** and stays in the owner's column: the Apple project needs
macOS, and no amount of Linux substitutes for it.

The gate is unchanged and green: nothing desktop reads this directory, and
`gen/schemas/` keeps its own narrower ignore rather than one that would have
swallowed the new project.

No new document was written for milestone 0.4 in the pass that produced this.
`ACCEPTANCE-0.4.md` already lists what remains and is `ACTIVE`; a second page
repeating it is the duplication `docs/repodocs.md` asks to check for before adding
a documentation file. It is amended instead, in this same commit.

## 1.6.10 - ApplicationBlocked says which call refused, and why

Twenty-nine construction sites read `.map_err(|_| Error::ApplicationBlocked)`.
Every one threw the underlying error away at the boundary, so the variant that
reaches a user names a category and nothing else. The queued intermittent — two
recovery tests failing once with `ApplicationBlocked` in `stage_receiver_edits`,
then surviving twelve runs — was **undiagnosable by construction**: no output it
could produce would say which of a dozen calls had refused, or why.

The variant carries `cause` and its message prints it. The mechanical sites pass
`e.to_string()`; the four that decide "blocked" on their own now state the reason
the code already knew — a captured file gone, a saved note no longer matching its
captured base revision, or the error a lock timeout was not.

`Error::Busy` is untouched, which matters: the match that maps `LockTimeout` to
`Busy` and everything else to `ApplicationBlocked` kept both arms, so lock
contention still reads as contention and is not swallowed into the new message.

This does not fix the intermittent, and the queue item says so. It removes the
reason the intermittent could not be studied: the next occurrence names itself.
Eighty-one tests pass, five of which match the variant and did not need to care
about the cause.

## 1.6.9 - two builds sharing one tree stop corrupting the version placeholder

Reproduced, explained and closed. Both build scripts do the same four things
around a build: copy `tauri.conf.json` aside, stamp the version into it, build,
copy the copy back. Each is correct alone and the pair does not compose. A second
build starting while the first holds its stamp copies aside a file that is
**already stamped**, and its restore writes that back permanently — so the tree
keeps a real version where the committed `0.0.0` belongs, and the next
`tools/check.sh` fails at `version placeholder` for a reason that has nothing to
do with whatever it was testing. That is what happened here on 17/09.

The repro is two cycles of copy-stamp-hold-restore, offset by 200 ms, with the
stamp held for the length of a build rather than the milliseconds a stamp takes.
An earlier attempt with no hold did not reproduce in 80 cycles, which is why the
first pass concluded "not reproducible" — the window is the build, not the write.

**The guard is before the copy, and that placement is the finding.** The first
version put it inside `stamp-version.sh`, and the race survived: the second
process was refused its stamp but had already copied the stamped file, and its
restore still made it permanent. The damage is in the copy. Both build scripts
now refuse to start against a tree whose config is not the committed placeholder,
and `stamp-version.sh` keeps its own refusal as the backstop for anything that
stamps without going through them.

Measured: the same race, with the guard, fires seven refusals and leaves the
config byte-identical. `test_an_already_stamped_tree_is_refused_before_the_backup`
asserts the refusal and that nothing was written over, and fails against the
previous script.

The `.continue/` item asked to reproduce before changing anything, and is removed
here rather than in a later tidy — it described finding the cause, and the cause
is found.

## 1.6.8 - the publish that already ran leaves the queue

`.continue/` holds work that does not exist yet, and an item leaves it when the
thing it describes exists. **Publicação de release** described one act — run
`./build-local.sh --publish` once — and that act ran on 17/09: `TuraNotes_1.6.3`
deb and AppImage ingested at the download service, both updater feeds published
and verified twice, and the project page stopped saying "Em preparação".

The item stayed anyway, because I ran the publish and did not go back to the
document my own work had just aged. That is the failure the rule about fixing a
stale document in the same pass exists to prevent, and leaving it would have sent
the next reader to publish something already published.

What actually remains is not publishing but **accepting**: an update between two
installed versions, on each of the four formats, which no script infers. That was
already the **Atualização desktop** item, so this one is removed rather than
rewritten, and what it knew — that the publish is done, and which artifacts and
feeds are live — is folded into the item that carries the rest.

## 1.6.7 - the Linux build prints the step clock the macOS half already had

`build-local.sh` has timed itself since it was written: each phase opens with a
banner carrying the elapsed time, and the run ends with a table of every step
and a total. On Linux it execs `tools/build-linux.sh` before that block is ever
reached — so a Linux release printed no banner, no table and no total. The only
durations it ever reported were Vite's `built in 324ms` and cargo's ``Finished
`release` profile in 17.37s``, and both of those are one stage inside one step
of a run that takes minutes.

That leaves two ordinary questions unanswerable on the platform that actually
ships: which phase is worth optimising, and whether this machine is slower than
the other one. It is also the third instance of the same shape — the publish
ordering (1.1.14) and the unstamp before the fingerprint (1.1.19) were both
"macOS does it one way, Linux the other, and nobody noticed because only one
side is exercised" — so it is fixed the way those were: one implementation that
both sides call, instead of two that drift.

`tools/build-clock.sh` is that implementation — `step`, `_summary` and
`_clock_abort`, sourced by both scripts, sourcing being what starts the clock.
The Linux pipeline now names every phase it runs: sync, publish preflight, reuse
check, prerequisites, dependencies, signing preflight and stamp, compile and
bundle, names and checksums, upload and ingest. A run that aborts prints one
line — `❌ build aborted after 2m 04s (Linux, exit 42)` — rather than the table,
because a table of steps for a build that produced nothing reads like a build
that worked.

The Linux script also took the EXIT trap shape the macOS one uses: one trap,
installed once and after the option parsing rather than around the compile,
restoring the committed `0.0.0` placeholder *and* reporting how long the run
lasted. It used to install that trap inside the branch that compiles, so a
failure before that branch — a missing library, an unreachable publish host —
ended the run with whatever the failing check printed and nothing about the
build around it.

Measured on the packaging suite, which grew two cases: a successful run opens a
banner for each phase it ran and ends with a table whose heading names the
platform; a failed one prints the abort line with its exit code and no table.
`_BUILD_OS` is set with an `if` rather than `[ … ] && …`, for the reason already
written over the last statement of `build-local.sh`: a top-level AND-list whose
test is false is a non-zero status under `set -e`, and written the short way the
clock would have aborted every build that is not macOS — which is every build it
was added for.

## 1.6.6 - the version stamp stops rewriting the copyright line

`tools/stamp-version.sh` reads `tauri.conf.json`, sets one field and writes it
back with `json.dump(conf, f, indent=2)`. The default there is
`ensure_ascii=True`, so every non-ASCII character comes back as an escape, and
the copyright's `©` was rewritten on every stamp. Both spellings parse to the
same string, so nothing has ever shipped wrong and no build was affected.

It cost an afternoon anyway. A stamp left behind by a build that did not restore
its backup showed up as **two** changed lines — a version and a mangled
copyright — which reads like two writers rather than one, and sent the search for
a concurrent process that was never there. A stamp that edits one field should
produce a one-line diff, so that a leaked one is legible at a glance.

Measured before: four differing lines. After: two, which is the version line
changing. `test_stamping_changes_only_the_version_line` asserts exactly that and
fails against the previous script, naming both lines it touched.

What this does **not** explain is why a stamp was left behind at all. Both build
scripts restore the committed placeholder on exit, including on failure, and
neither the packaging suite alone nor a full gate run reproduces it. That is in
`.continue/` as its own item, to be reproduced before anything is changed for it.

## 1.6.5 - remote MCP answers at POST /v1/mcp

Milestone 0.7. One endpoint, one JSON-RPC message per request, one JSON
response. No SSE stream: none of the eight tools notifies, samples or elicits,
and a stream with nothing to carry is a listener to maintain for no behavior.
A notification — no `id` — gets `202` and an empty body, which is the stdio loop
writing nothing, expressed in HTTP.

**Nothing about authorization is re-implemented, and that is the delivery.** By
the time the handler runs, the credential has been authenticated in constant
time, rate-limited per IP and per token, refused if it carried `Origin`, and
audited. The `AgentConfig` it builds — workspace, scope, permissions, review — is
the same one the REST routes build two screens below, and `tools/list` is
filtered by the same permission map the stdio binary uses. A credential holding
only `Read` is told about `notes_list` and `notes_read` and nothing else: the
catalogue is the authorization surface, not a menu.

`Session::stateless()` is where the design met the first real question. The gate
that refuses a second `initialize` is correct on stdio, where the connection *is*
the session, and wrong over HTTP, where each request carries its own credential
and nothing survives between them. The first cut set `initialized: true` to open
the gate and thereby disabled the `initialize` branch itself — the test caught it
answering `Method not found` to a handshake. `Session` now carries whether the
transport keeps anything, `Default` is written out rather than derived so a
derived `false` cannot quietly turn stdio into the other transport, and
`Mcp-Session-Id` is echoed when sent and never required.

Four tests, and one of them found a real thing. `server/notes-server/tests/http.rs`
covers the filtered catalogue, the refused unlisted tool, the echoed session
header and a scoped read that must not return the marker planted outside it.
`server/tests/mcp.py` runs a real process with two real credentials through
`initialize` → `tools/list` → create → read → update → stale update, and asserts
the file on disk. It is its own process rather than an addition to `smoke.py`,
because that suite already spends most of a 120/min per-IP budget and these calls
are what would push it over.

What the smoke found: a note created with CRLF reads back as `\n` and stays CRLF
on disk. Byte preservation reaches through MCP unchanged, and the test now says so
out loud instead of asserting the wrong half of it.

## 1.6.4 - write the contract remote MCP is measured against

`docs/MCP-0.7.md`, status `PROPOSED`: nothing in it is built, and it moves to
`ACTIVE` only when the thing exists. It exists now because reading the two halves
made the milestone smaller than the queue item implied, and that is worth writing
down before building rather than discovering twice.

The finding: `server/notes-server` already builds the same `AgentConfig` out of a
credential — workspace, scope, permissions, review — and calls the same
`AgentService` the stdio MCP calls. Its REST routes are already a verb-to-tool
mapping. So remote MCP is a second envelope over a call path that is already
authenticated, already scoped and already shared, not new behavior over notes.

What the contract settles: one endpoint, `POST /v1/mcp`, one JSON-RPC message per
request, and no SSE stream, because none of the eight tools notifies, samples or
elicits and an idle stream is a listener to maintain for no behavior. The bearer
credential is the one REST already uses. `Mcp-Session-Id` is echoed when sent and
never required, because over HTTP each request carries its own credential and
making correctness depend on state the transport does not keep is a bug waiting
for a proxy to expose it.

## 1.6.4 - answer tools/list from one catalogue instead of two

`fn tools()` and the JSON-RPC envelope were private to
`crates/notes-mcp/src/main.rs`, which is where they had to stop being: the server
cannot call into a binary. Building the remote transport against a copy would put
two descriptions of every tool's schema in the tree, and a schema that drifts
gives no sign until an agent sends an argument the other half rejects.

They move to `crates/notes-mcp/src/lib.rs`. The binary keeps its stdio loop and
nothing else. `Session` carries what the handshake established, with
`Session::stateless()` for a transport that authenticates every request on its
own — the gate stays real where the connection is the session, and is open where
there is none, rather than being silently absent.

No behavior changes, and the proof is that the six stdio tests pass untouched:
they spawn the real binary and speak the protocol, so they cannot tell a refactor
from a rewrite except by its results.

## 1.6.4 - the roadmap named six MCP tools and the code has eight

`roadmap.md` §0.7 listed `notes_list`, `notes_search`, `notes_read`,
`notes_create`, `notes_update` and `notes_move`. The stdio server has shipped
`notes_append` and `notes_delete` since 0.3, each behind its own permission.

Correcting it is part of producing 0.7 rather than a separate tidy: a contract
written against a stale roadmap would have specified a remote surface two tools
narrower than the local one, and the milestone's whole rule is that MCP is a layer
over the same calls, not a second implementation with its own inventory.

## 1.6.3 - name only the release that is actually missing its attachments

The queue's **Anexos minor perdidos no Build** item said 1.4.0 and 1.5.0 both
carry no attachment at all, and told whoever picks it up to dispatch the Build
for 1.5.0. Measured against the releases today: 1.4.0 has zero, 1.5.0 has
fourteen, 1.6.0 has fourteen. Only 1.4.0 is still empty, and the recovery it
names would have rebuilt a version that no longer needs it while leaving the one
that does.

The item now names 1.4.0, carries the measurement and its date, and keeps the
consequence that makes it worth doing: `deploy-server.sh` derives `X.Y.0` and
would fetch a file that is not there. The cause stays fixed in 1.5.5 and the act
stays the owner's.

A queue item is the only place unbuilt work exists, so an item that describes the
wrong target is worse than a missing one — it sends the next person to rebuild
something that is already whole.

## 1.6.2 - correct the claim that the old pull test passed for the wrong reason

The 1.1.11 entry ends by saying the earlier `test_failed_pull_stops_before_stamping`
passed for the wrong reason, because a `git` faked to fail at everything takes
the not-a-checkout branch and never reaches the pull. That is false about the
test it describes. The script that test was written against made exactly one
`git` call — `git pull --ff-only`, under `set -e` — so a blanket fake reached
that call and the build aborted on 17, which is precisely what the test
asserted. Verified by reading the script as it stood at that commit.

The not-a-checkout branch arrived with 1.1.11 itself. So the selective fake was
a consequence of the new script, not the repair of an old mistake, and the
sentence blamed a working test for a gap the same change had just introduced.

The 1.1.11 entry is not rewritten — this file never is. A dated correction is
appended inside it, adding without removing, so a reader who lands on that entry
alone meets the claim and its correction together. The published Release for
1.1.11 carries the same body and is edited to match, because `tools/release.sh`
skips a version that already has a Release and would never revisit it. The
commit message itself stands as written: history is not rewritten either.

## 1.6.1 - the deb installs over the package it was renamed from

```
dpkg: error processing archive TuraNotes_1.3.6_amd64.deb (--install):
 trying to overwrite '/usr/bin/notes', which is also in package notes (0.11.11)
```

That is what a Tura Notes package has done on a machine carrying a pre-1.0.0
release, every version since 1.0.0. ADR-069 renamed the product and **kept** the
`notes` binary, the identifier and the data paths on purpose, so that installed
users kept their settings and their workspace. The name it could not keep is the
one nobody writes: the bundler derives the **package** name from `productName`,
so the package became `tura-notes` while every path inside it stayed where it
was — and dpkg does not own files, packages do. The identity that was preserved
is exactly the identity that refuses the upgrade.

Nothing caught it because nothing in the build, the gate or CI ever installs a
package over an older one. It surfaced when the owner typed `dpkg -i`.

ADR-082: the rename is **declared**, not performed. The deb now carries
`Conflicts: notes (<< 1.0.0)` and `Replaces: notes (<< 1.0.0)` — both, because
each alone is the wrong half. `Conflicts` by itself refuses the install politely
and permanently; `Replaces` by itself overwrites the file and leaves the old
package installed, still claiming `/usr/bin/notes` and still shipping a
`notes.desktop` that points at it. Together they are the one operation dpkg
performs unforced: remove the old, install the new. `--force-overwrite` reaches
the same screen and leaves the machine in the state `Replaces` alone produces.

**The bound is `<< 1.0.0`, and the claim reaches no further.** Every release
under the old package name was a `0.x`; `notes` is a generic enough name for the
archive to give to somebody else, and an unbounded `Conflicts: notes` would
remove *their* package on any machine that had it. No `Provides`: nothing
depends on the old name. No rpm equivalent either — rpm packaging arrived at
1.0.3, after the rename, so no rpm ever carried the old name, and the AUR
package kept its `notes-bin` name throughout.

**What it measured.** The 1.6.1 deb was built and read back: `dpkg-deb -I` shows
both fields in the control file. Then `dpkg --dry-run --install`, against this
machine's own database, where 0.11.11 is still the installed package:

```
dpkg: considering removing notes in favour of tura-notes ...
dpkg: yes, will remove notes in favour of tura-notes
```

A dry run changes nothing — it could not even open `/var/log/dpkg.log` — so the
install itself is still the owner's step, with root. The new
`DebianRename` test asserts both fields in the committed configuration and that
the binary name they exist for is still `notes`; it was re-broken twice to
confirm it fails, once with the declaration removed and once with `Replaces`
alone, which is the half-fix somebody will reach for.

## 1.6.0 - the deploy refuses a server binary it cannot prove came from us

ADR-081 implemented. `deploy-server.sh` fetches the `.minisig` beside the
tarball and verifies it with `minisign` against a public key committed in this
repository, **before `tar` and long before `/usr/local/bin`** — extracting an
unverified archive is already trusting it. A missing pinned key, a host without
`minisign`, an absent signature and a signature that does not match are four
refusals, not four skips.

**Refusing does not stop the server.** The running binary keeps running: a
mismatch is far more often a publishing mistake than an attack, and turning one
into an outage of every paired device's notes would be a second failure caused
by the first. The test asserts that too — `systemctl` may not appear anywhere in
the failure path.

`tools/sign-server-release.sh` is what the owner runs: `init` generates the pair
once and **refuses to overwrite** an existing key, because regenerating over one
in use silently invalidates every signature already published and the symptom
appears in a deploy, on a host that is serving. Signing downloads the release
asset, verifies its checksum *before* signing — signing a truncated download
publishes a valid signature over wrong bytes, which is worse than not signing,
since it passes the deploy and installs a binary that will not execute — and
verifies the result against the **committed public half** rather than the
private key that just produced it, which is what catches a restored backup or
last year's key here instead of on the host.

**Two of my own assertions were decoration, and the negative control is what
said so.** `minisign -Vm` before `install` passed a regression that moved
verification past the extraction; checking that `[ -f "$pubkey" ]` appears
passed `[ -f "$pubkey" ] || true`. They assert the ordering against `tar` and
the guarded *form* now, and each was re-broken to confirm it fails. The checks
also run before the ordering ones, so deleting a step reports what is missing
instead of a `substring not found` traceback.

**ADR-081's decision 2 is corrected in the same pass, and the correction is the
honest part of this commit.** It said the Release asset would be *produced* by
the same local act as the desktop bundles. Implementing it showed that act does
not exist — neither `build-local.sh` nor `tools/build-linux.sh` builds
`notes-server`, and what they publish goes to the owner's download service, not
to GitHub Releases. CI keeps building and attaching; the signature is what moves
offline. That closes asset substitution, which is what the finding was about,
and does not close a compromised CI, which is written into the ADR rather than
left for someone to discover.

**Nothing verifies yet, and that is the intended state.** No key exists, so the
deploy refuses — deny by default, `security.md` §3.5. The two commands that
finish it are in the queue and in `SELF-HOSTING.md`; only the owner can run
them, because the private half must never touch anything else.

## 1.5.7 - the connection test, against a server that is actually running

Every other test of `Remote::probe` answers it from a `TcpListener` with canned
bytes. That proves the mapping from a response to an outcome and says nothing
about DNS, TLS, a proxy in front of the server, or a credential a real server
issued — which is the half that fails in the field, and the half that cannot be
faked usefully.

`NOTES_PROBE_URL` and `NOTES_PROBE_TOKEN_FILE`, ignored by default, the same
shape `deep.rs` already uses for `NOTES_DEEP_ROOT`. It prints the outcome, the
status, the workspace, the scope, the permissions and the review flag, and never
the credential.

It earned itself immediately. The owner reported the panel saying nothing on a
real pairing attempt, and this separated the two halves in one run: against
`tura.samirhv.com.br` the Rust side answered `Granted · 200 · workspace
"personal"` with all five permissions. The fault is between the button and that
function, which is a much smaller place to look than "the connection test does
not work".

`SyncProbeOutcome` derives `Debug` so the outcome can be printed at all.

## 1.5.6 - the connection test's answer stops looking like the advice around it

`.device-probe` shipped in 1.3.8 with no rule in the stylesheet. The result
rendered as a plain paragraph between *Still needed before pairing…* and *Close
the workspace to review identities…* — three grey sentences in a row, one of
which was the answer. The owner installed the build, looked at the panel and
said *não sei, pelo que vejo é indefinido se está ou não funcionando*, which is
the sentence the whole feature was built to stop.

An answer indistinguishable from the advice around it has not answered anything.
The verdict is now a colour — green for a credential that works, red for
something that is not this machine's to fix, amber for something that is — and
the words still carry the reason. Three tones rather than seven, because a
colour can only say *done*, *not yours* and *yours*; the seven outcomes are what
the sentence is for.

A credential that works and requires server-side review is amber, not green:
pairing refuses it, so it is not a pass.

The three colours are `--good`, `--bad` and `--warn`, already checked at AA
against every surface by `tools/contrast.sh`; a tinted block would have been a
new surface nothing verifies. The tone map is exhaustive over the generated
union, like the sentence map beside it, so a variant added in Rust has to pick a
tone or fail the TypeScript build.

## 1.5.5 - the build stops cancelling the only version that builds anything

`build.yml` had `group: build` with `cancel-in-progress: true` at workflow
level, and the comment defending it stated the hole as a virtue: *"what has to
be installable is the newest — which is exactly the one this rule always
builds."*

**That does not hold for a minor.** Artifacts are built on `X.Y.0` and never on
a patch (ADR-036), so when the push of 1.5.1 cancelled 1.5.0's build, the newest
version was a patch, patches build nothing, and nothing ever rebuilt them.
1.4.0 and 1.5.0 both carry no server tarball at all — while `deploy-server.sh`
derives `X.Y.0` and downloads exactly that asset. The deploy is broken against
the last two minors, today.

The cancelling group moves to the jobs that cost something, where
`needs.what.outputs.version` exists and the group can be keyed on it:
`build-linux-1.5.0`, `build-arch-1.5.0`. A version is unique, so a minor's build
is never cancelled by a different one; re-running the same version still cancels
the older, which is the case where "the newest wins" meant something.

**Nothing is starved, which was the original and correct worry.** A patch's run
is the `what` job and nothing else — `build` comes back false and every
expensive job is gated on it — so the burst of Releases a working session
produces costs seconds, not nine minutes each. The protection was aimed at a
problem that the `build` gate had already solved on its own.

Validated with `actionlint`, which confirms `needs` is a legal context in a
job-level `concurrency` — the thing that makes this possible at all — and
reports no finding this change introduced: the four it does report on the file
are byte-identical to the ones it reports against `HEAD`.

The cause is fixed; the two Releases that already lost their assets are not, and
that stays in the queue. Rebuilding them is a `workflow_dispatch` that publishes
artifacts, which is the owner's call rather than a repair to make quietly.

## 1.5.4 - ADR-081: the server binary is signed with a key CI never holds

The review of 1.5.3 left one finding unfixed on purpose, because "sign it"
answers none of the three questions inside it. This is the decision; the work is
queued.

**What the checksum was actually claiming.** `deploy-server.sh` fetches the
tarball and its `.sha256` from the same GitHub Releases URL, and `build.yml`
produces both in one step on one runner. Anyone in a position to serve a
different tarball is in a position to serve its digest. The script's comment
claims only truncation and is right to; the ADR is about the claim nobody was
making.

**Why the asymmetry with ADR-074 exists at all** turns out not to be a
difference of principle. The macOS and Windows jobs are `if: false` (ADR-024),
so those bundles come from `build-local.sh` on the owner's machine — where the
key is. The Linux job runs in CI, where it is not. The artifact is built where
the key is absent, and the signature went missing with it.

The three decisions: **the key never enters CI**, because a key in a workflow
secret is usable by anything that can make a workflow run, and signing there
would move the trust boundary from GitHub-the-CDN to GitHub-the-CI and call it
provenance. It is a **separate** minisign key from the updater's, whose public
half ships inside every installed desktop application — one compromise should
not have two blast radii. **CI keeps building the binary unsigned** as a check
that it compiles, and the published asset comes from the same local act that
already produces the desktop bundles. And **a deploy that cannot verify changes
nothing and does not stop the service**: a mismatch is far likelier to be a
publishing mistake than an attack, and turning one into an outage of every
paired device's notes is a second failure caused by the first.

**A precondition the ADR names and does not fix.** 1.4.0 and 1.5.0 carry no
server tarball at all. `build.yml` has `concurrency: cancel-in-progress: true`,
and the minor's artifact build was cancelled by the next push; everything after
was a patch, which builds nothing by design. The workflow's comment accepts
losing artifacts on an intermediate version because "what has to be installable
is the newest" — which does not hold for a **minor**, since the newest is
usually a patch and a patch never rebuilds it. `deploy-server.sh` derives
`X.Y.0` and would download an asset that does not exist. Signing something that
is not being published is not worth doing first, so both go to the queue in
order.

Nothing is implemented here. The ADR says so on its status line and the queue
carries the work, because `.continue/` is where work that does not exist lives.

## 1.5.3 - the deploy stops instead of reporting success when a step fails

`deploy-server.sh` runs under `set -uo pipefail` and deliberately not `-e`, so
every failure path is explicit and the message names the step. Three commands
had been left without their `|| fail`, and the worst was inside the block that
exists to prevent exactly this.

**The self-pinning copy could report a successful deploy in which nothing ran.**
The block copies the script to `/run` and `exec`s the copy, so a `git pull`
cannot swap the file underneath a running deploy — the header cites a real case
where that skipped a step in silence and still reported success. But `cp` was
unchecked, `mktemp` leaves an **empty** file, and `bash` on an empty file exits
**0**. A failed copy therefore made `exec` run nothing, successfully, and the
orchestrator printed a green deploy. Measured against the previous version of
the block with a `cp` that returns 0 without writing: **exit 0, no output**.
After: exit 1, `a cópia fixada em … saiu vazia`.

The content is asserted, not just the exit code, and that is the point rather
than belt-and-braces: `/run` is a tmpfs, and a full one lets `cp` return 0
having written zero bytes. The check is on the property the next line depends
on.

The other two are the same shape one step down. `mkdir -p "$(dirname "$STAMP")"
&& printf … > "$STAMP"`: a failed `mkdir` skipped the `printf` and failed
nothing, leaving no stamp — so the next deploy re-downloaded the binary and
restarted a service that holds notes, believing it had never installed. And
`systemctl daemon-reload` was unchecked immediately after the unit file had been
rewritten, so a failure there would have had the `restart` below bring the
**old** unit up and report success.

`server/tests/cotenant.py` asserts the class rather than the three lines,
because the next one is a fourth command somebody adds without the suffix: every
line starting `cp`/`mkdir`/`install`/`systemctl`/`mv`/`tar`/`printf`, outside
comments and across `\` continuations, must carry `|| fail`. Plus the one
property no exit code reports — that the pinned copy has content, checked before
the `exec` rather than after. Both verified by removing them: the first names
the line and the command, the second says the copy is exec'd unchecked.

Finding 2 of the same review is deliberately **not** here. The server binary is
verified by a checksum fetched from the same URL as the tarball, which catches
truncation and not substitution, while the desktop updater has a pinned key and
signature verification (ADR-074). Closing that asymmetry decides where a private
key lives, who signs in the release pipeline, and what a deploy does when a
signature fails on a host that is already serving. That is an ADR, not a line in
this script.

## 1.5.2 - one session per worktree

Two agent sessions shared this working tree for the length of a review, and the
rule is written from what that produced rather than from principle:

- A blanket `git add -A` in one session swept the other's scratch file into its
  commit and published it, with a stray 16-byte file from the repository root
  alongside.
- The `rustls` security bump of 1.4.4 was reverted in `Cargo.lock` underneath
  the session that made it, between the command that wrote it and the command
  that read it back. It was caught only because the version was re-read; a
  commit two seconds earlier would have shipped an empty fix.
- Two `cargo test` runs against one `target/` produced a failure that twelve
  subsequent runs could not reproduce, and it is still queued as unexplained.

None of those was anybody's mistake. They are what concurrent writers to one
tree produce, and care inside a session cannot prevent them, because the other
session is not in it.

The rule goes in `CLAUDE.md` and `AGENTS.md` **outside the marked echo blocks**:
it is local, and written inside the markers it would be erased by the next fleet
regeneration with nobody noticing. It carries the practical form —
`git worktree add`, and the `core.hooksPath` a fresh worktree needs the same way
a fresh clone does — and what to do when a session inherits a shared tree
anyway: say so before committing, `git add <path>` rather than `-A`, and re-read
`version.md` and `git log` immediately before writing a commit.

## 1.5.1 - a missing tool is a failure, not a warning

`tools/check.sh` had two steps that printed `WARNING, not run` and let the gate
finish green: the Windows cross-check, when rustup or the MinGW compiler was
absent, and `rust advisories`, when `cargo-audit` was not installed.

The second one had been silently skipped on the owner's machine for its whole
life. CI ran it and was red on it, and a real `rustls` TLS 1.3 handshake flaw —
on the path every device sync request and every signed update download takes —
sat inside that red for two versions (1.4.4). The local gate said "all green"
the entire time. **The difference between a check that was skipped and a check
that passed has to survive into the exit code**, or the two are the same thing
to whoever reads the output.

`require_tool` installs what can be installed unattended — `cargo install
cargo-audit --locked` — and fails if it cannot. `missing` prints the step with
`FAILED, not run` and the one command that fixes it, which is what the warning
was useful for; what it no longer does is let the run claim to have checked
something it skipped.

**`NOTES_NO_WINDOWS_CHECK=1` is now the only way that step does not run.** An
escape hatch somebody chose, in writing, in the environment, is a skip and
prints as one. A tool nobody noticed was missing is a failure. The file's own
header argued for exactly this one paragraph above the code that contradicted
it — *a check that silently opts out is not a check* — and the header is
corrected in the same pass.

Verified by asking for a tool that does not exist and cannot be installed: the
step prints `FAILED, not run` and `fail` is 1.

## 1.5.0 - the one-second rule is asserted where its numbers came from

ADR-080, amending ADR-034. **The criterion does not move** — `workspace_open`
returns and the tree appears in under one second, at any size. What moves is
where that number is a verdict.

The ceiling was asserted as a wall clock on all three platforms. On
`windows-latest` the same 2 160 directories that open in ~10 ms here measured
**1 243 ms**, on a commit whose contents were a Linux-only test file, a queue
row and `Cargo.lock` — nothing that could slow an open. The next commit was
green and the one after red again on a different test. The number was reporting
a contended runner scanning a tree created milliseconds earlier, not the code.

**Why that gets an ADR instead of a bigger number.** This repository has just
paid for the answer: `cargo audit --deny warnings` sat red on eight advisories
nobody could act on, and a real `rustls` TLS 1.3 flaw — on the path every sync
request and every signed update takes — lived inside that red for two versions
before anyone read past it. A check that is red for a reason which is not the
code spends the attention the next real finding needs.

So: asserted on Linux, the platform whose numbers the rule was written from and
the least contended runner; **measured and published on every platform** into
the CI job summary, with the directory count and whether it was asserted. An
assertion that is dropped without a reading in its place leaves a criterion
nothing reports the drift of, which decays faster than a flaky one.

`received_bytes_remain_pending_until_explicit_application` gets
`#[cfg_attr(windows, ignore = …)]` with the queue item named in the reason —
intact on Linux and macOS, skipped only where it is intermittent, and not
weakened anywhere. It has no diagnosis and the honest ways to get one need a
Windows machine.

The ADR says what this is not: a licence to move an assertion to a friendlier
platform when it goes red. The test here was measuring the runner and not the
code, demonstrably — same input, three verdicts across commits that could not
have changed it. A test that fails because the code is slow on a platform is a
bug on that platform, and it is fixed there.

Verified both halves. The assertion still fails when it should: forcing the
Linux branch on with an impossible ceiling produces
`2 160 directories took 11.01 ms … over the one-second rule`. The publication
produces a markdown table in `$GITHUB_STEP_SUMMARY` and is silent outside
Actions. Both changes cross-check clean against `x86_64-pc-windows-gnu`.

`ADR-034` rule 1, `ARCHITECTURE.md`'s one-second section and
`ACCEPTANCE-0.1b.md`'s test row are corrected in the same pass.

## 1.4.7 - version.md had a literal backslash-n where a newline belonged

1.4.6 was written by a Python snippet inside a quoted heredoc, where `"\\n"`
is two characters and not a line ending. `version.md` came out as
`1.4.6\\n` — six bytes of version and two of garbage.

**Nothing caught it**, and the reason is the tolerance that exists for good
reasons: `docs/versioning.md` says the version is the *first* semver in the
file, so a bare string and a markdown document both satisfy it. `1.4.6\\n`
satisfies it too. The `pre-push` hook read 1.4.6, compared it against the
remote, and passed — correctly, by the rule as written.

So the file is corrected and the tolerance is left alone. Narrowing "first
semver" to "exactly one semver and a newline" would break the markdown form the
rule deliberately allows, to catch a typo that a `printf` does not make in the
first place.

## 1.4.6 - the Windows job is intermittent in two different places

With ubuntu, Arch, the advisories and the contract checks green, `rust
(windows-latest)` became the only red left — and it turns out to alternate on
commits that cannot have caused it:

| version | Windows | what failed |
|---|---|---|
| 1.4.3 | red | `the_tree_appears_in_well_under_a_second` — 2 160 directories in **1 243 ms** against a 1 000 ms ceiling |
| 1.4.4 | green | — |
| 1.4.5 | red | `received_bytes_remain_pending_until_explicit_application`, `control.rs:901`, the peer log holding 3 where 4 was expected |

Two different tests, and the only commits between them touch a Linux-only test
file, a queue row, `Cargo.lock` and CI YAML. 1.4.4 is the `rustls` bump and it
is the one that passed, which exonerates the dependency change specifically.

**Neither is fixed here, and the first one should not be fixed quietly.**
ADR-034 promises the tree appears in under a second at any size, and 1 243 ms on
a contended shared runner is not evidence that a user's machine misses it —
but loosening a product criterion's assertion to make CI green is a decision
with an ADR attached, not a patch. The second has no diagnosis at all and wants
a Windows machine to get one.

They go to the queue with their evidence instead. This is the same call as the
`recovery` flake recorded in 1.4.3: an intermittent failure nobody wrote down is
one somebody rediscovers.

## 1.4.5 - eight advisories nobody can act on stop hiding the ones we can

`cargo audit --deny warnings` had been failing CI on eight `unmaintained` and
`unsound` warnings, and none of the eight is this repository's to upgrade: five
`unic-*` crates arrive through Tauri's `urlpattern`, `glib` and
`proc-macro-error` through GTK on Linux, and `ttf-parser` through `pdf-extract`.

Leaving them red was not the safe direction. **RUSTSEC-2026-0285 — a real TLS
1.3 handshake flaw in `rustls`, on the path every device sync request and every
signed update download takes — sat in the middle of them for two versions and
was found only by reading past them** (1.4.4). A permanently red check is one
nobody reads, and this one had already cost a genuine finding.

`.cargo/audit.toml` names all eight with their source and the condition that
retires each: the `unic-*` family leaves when Tauri drops `urlpattern`, the GTK
pair when Tauri moves to glib 0.20, and `ttf-parser` is flagged as the only one
that is our own choice to revisit, since `pdf-extract` is a dependency this
workspace picked. The file says in as many words what may not go in it: a
vulnerability is fixed or the dependency goes, and 1.4.4 is the precedent.

Everything not listed still fails the build — verified by deleting one ID and
watching `cargo audit --deny warnings` go back to exit 1, then restoring it.

The GTK pair is worth one more note: it is invisible on macOS and Windows, where
GTK is not in the dependency tree at all. A gate run on a Mac cannot see those
two, which is why they were only ever red in CI.

## 1.4.5 - the co-tenant check needs a binary, and `contracts` builds nothing

`server/tests/cotenant.py` joined the `contracts` job in 1.4.2 and failed on the
first run: it needs `target/debug/notes-server` on disk, and that job's whole
premise is that it compiles nothing. It had passed locally for the worst reason
— the binary was already sitting in `target/` from an earlier build — which is
exactly the kind of green a clean runner exists to refuse.

It moves to `server HTTPS container`, which already has a toolchain and is about
the server, and builds `notes-server` before running it. The other seven checks
stay: the same CI run proved them on a machine with no `target/` at all.

**The grouped step earned itself on its first outing.** One check failed, the
seven after it still ran and reported, and the step exited non-zero. As eight
separate steps the first failure would have hidden the rest, and the answer to
"is anything else wrong" would have cost another push.

## 1.4.4 - rustls carried a TLS 1.3 handshake flaw on both transport paths

`cargo audit` reports **one vulnerability**, not only the unmaintained warnings
that were drowning it in the log: RUSTSEC-2026-0285, medium (5.3) —
*TLS 1.3 handshake messages incorrectly accepted across encryption level
boundaries* — against `rustls 0.23.44`, fixed in 0.23.45.

It is not an incidental transitive crate. It is a direct dependency of
`notes-sync-client`, and it backs both paths where this product speaks TLS:
`reqwest`, which carries every device sync request to the server, and
`tauri-plugin-updater`, which downloads the signed desktop update. ADR-074 pins
the updater's public key and verifies the signature before installing, so a
tampered payload is still refused — but the transport underneath it was the one
with the advisory.

`cargo update -p rustls` moves it inside its own semver range: one line of
`Cargo.lock`, no API change, no code change. `cargo audit` then reports no
vulnerabilities.

**It had not been seen locally because the tool is not installed on this
machine**, and `tools/check.sh` degrades that step to
`WARNING, not run — install it once` rather than failing. That degradation is
the right call — the same one the Windows cross-check makes — but it means the
local gate and CI disagree about what green means, and CI is the one that had
been red. Installing `cargo-audit` is what turned eight lines of unmaintained
noise into a finding.

## 1.4.3 - the Linux-only watcher test still read `degraded` as a field

Moving the watcher's setup onto its own thread — the fix that stopped
`start_watch` costing 270 ms of held service mutex on macOS — turned
`Watch::degraded` from a public field into a method, because the answer now
arrives after the caller already holds its `Watch`.
`crates/notes-fs/tests/watch_walk.rs` still read it as a field, in four places,
and the file is `#![cfg(target_os = "linux")]`.

**So the macOS gate compiled none of it and was green.** CI was red on
`rust (ubuntu-latest)` and on the Arch job for two versions, with
`error[E0615]: attempted to take value of method `degraded``.

The fix is not the parentheses. `degraded()` is `None` until the thread has
tried, which the API says in as many words, so a guard that asks the moment
`watch()` returns reads `None` on a machine that cannot watch at all — it would
have compiled and stopped skipping, and the test would have failed on the
assertions instead. `fail()` records the reason and clears `walking` together,
so each test asks where its own shape allows:

- `the_walk_reports_its_progress_and_finishes` already polls until `!walking`;
  the guard moved below that loop and reads `WatchProgress::degraded`.
- `dropping_the_watch_stops_the_walk_where_it_is` drops the `Watch` before the
  walk starts, which is its whole point, so there is no moment at which asking
  the `Watch` would have an answer. It reads the reason from the counters it
  already keeps for the count.

Verified by reproducing the failure on this machine before fixing it:
`rustup target add x86_64-unknown-linux-gnu` and `cargo check --target
x86_64-unknown-linux-gnu -p notes-fs --all-targets` gave the same four E0615s,
and pass after. `notes-model`, `notes-markdown` and `notes-sync` cross-check
clean too; the rest of the workspace needs a Linux C cross-compiler for SQLite,
which this machine does not have.

**The gate cross-checks Windows and not Linux, and that is the gap this fell
through.** `tools/check.sh` says why the Windows round exists — `cfg`-gated code
the native target cannot see, two CI rounds spent on exactly that — and the same
argument covers Linux, where `PER_DIRECTORY` puts the watcher's only per-directory
walk. Adding the round is its own commit; this one repairs the break.

## 1.4.2 - eight contracts the local gate checked and no pull request did

`tools/check.sh` and `.github/workflows/ci.yml` are two lists of the same
contracts, and two lists drift. Comparing them command by command found eight
checks that existed only in the local gate:

- `tools/ts-serde.py` — a serde wrapper declares its wire shape
- `tools/doc-status.sh` — every document declares one of the five statuses
- `server/tests/cotenant.py` — the co-tenant templates and the credential wrapper
- `tools/tests/test_build_linux.py` — Linux packaging orchestration
- `tools/tests/test_updater_release.py` — updater publication
- `tools/tests/test_build_local.py` — the macOS build script
- `tools/tests/test_selfhosting_doc.py` — the guide matches the code
- `tools/tests/test_env_report.py` — the env report is not a hand-written IPC shape

**A pull request that broke any of them merged green.** Three of the eight guard
things a reviewer cannot see by reading the diff — that the Apache template does
not take the other eight sites down, that the self-hosting guide still describes
the commands the code actually has, that a newly generated binding matches the
wire — and the local gate only runs when somebody remembers to run it. That is a
convention, not a gate, and the distinction is the whole reason this repository
writes checks instead of rules.

They run in `contracts`, the job that deliberately builds nothing: all eight are
pure `python3`/`bash`, with no toolchain, no system package and no network. They
are one step rather than eight because a failing step hides the ones after it,
and "what else is broken" should not cost another push — every check reports,
and the step fails if any did.

Verified by running the block exactly as the workflow will: eight green and exit
0, then with `RelPath`'s `#[ts(type = "string")]` deleted — one `::error::`, the
other seven still reported, exit 1. A grouped step that swallowed a failure
would have looked identical to a passing one from the outside.

The first comparison was wrong in the other direction and worth recording: it
matched step *names* rather than commands and reported `i18n keys resolve` as
missing when CI already runs `tools/i18n-keys.py`. Redoing it against the
commands is what produced the eight above.

## 1.4.1 - the serde/ts check could not see the two ids every payload carries

`tools/ts-serde.py` asserts that a type ts-rs cannot parse — `transparent`,
`try_from`, `into` — also carries an explicit `#[ts(type = "…")]`, because
without one the generated binding describes `{0: T}` while the wire carries a
bare `T`. It was green. It was green over a blind spot.

The parser read one line at a time and ended an attribute block at the first
line that was not an attribute, so a derive written across lines ended at its
own second line:

    #[derive(
        Debug, Clone, Copy, …, Serialize, Deserialize, TS,
    )]

That is exactly how `notes-model/src/ids.rs` writes `uuid_newtype!`, and the two
types it declares are `WorkspaceId` and `NoteId` — the identifiers on nearly
every IPC payload there is. A second miss compounded it: the item line inside
the macro reads `pub struct $name(Uuid);`, and a pattern requiring `\w` after
the keyword does not match a metavariable. Removing the `#[ts(type = "string")]`
from either one left the check reporting success.

Attributes are now accumulated until their brackets balance, string literals are
removed before those brackets are counted, and `$name` is accepted as a name.
Verified the way the claim deserves — by deleting the override at each of the
three real sites in turn and watching the check name the file and the line:
`SearchId`, `$name` in `ids.rs`, `RelPath`. Before the fix, `ids.rs` was missed.

**The reason the blind spot survived is that nothing ever asserted a failure.**
So `SELF_TEST` runs first, on seven synthetic blocks including both the
multi-line derive and the macro form, in their violating and their compliant
shapes. A run that cannot tell the two apart exits non-zero and says its silence
means nothing, before it has looked at the repository at all. A check that has
never been seen to fail is a check nobody has tested — this one now tests itself
every time it runs.

The ten `warning: failed to parse serde attribute` lines stay. They are noise,
and they are allowed to be noise precisely because the pairing they announce is
asserted here instead — silencing them would have hidden the same signal one
level further down.

## 1.4.0 - the MIT licence the metadata had been claiming for 78 versions

`Cargo.toml` says `license = "MIT"`. `tauri.conf.json` says `"license": "MIT"`.
There was no licence text anywhere in the repository, which is the one thing MIT
actually requires: *the above copyright notice and this permission notice shall
be included in all copies or substantial portions of the Software.* A licence
named in metadata and shipped nowhere grants nothing — the reader has to guess
which MIT, from which year, held by whom.

`LICENSE` now says it, and `bundle.copyright` carries the same line into the
installers and the About dialog, which reads it back rather than holding a
second copy of the year.

Found while looking for a copyright string to suggest, which is the only reason
it was noticed at all.

## 1.4.0 - Help ▸ About is a dialog of ours, and it can be copied

1.3.9 put the platform's own About panel in Help, on the argument that it
already carries the name, the version and the copyright and that a dialog of
ours would be one more thing to translate, style and keep in step with a number
it does not own. That argument answers the question the owner asked first —
*which version am I on* — and nothing else, which is the flaw in it.

The questions that actually arrive with a problem had no surface anywhere:
which engine is drawing this window, where the data directory is, which folder
is open. They were readable, if at all, from three different screens, and
somebody reading five values off three screens transcribes one of them wrong.

So the dialog states all five and **copies them**, and the Copy button is the
reason it exists rather than a convenience on top of it. These lines get written
down in order to be sent to somebody else, and a platform panel cannot be copied
at all. The copied text is built from the rendered rows, so the paste cannot
drift from the screen.

The engine line is read from the window's own user agent, because a rendering
fault is an engine fault and "macOS 26" does not say which WebKit shipped inside
it. Windows is matched first: WebView2's user agent carries `AppleWebKit` too,
and checking that first would report every Windows install as WebKit. There is a
test for exactly that.

Help is emptied before the item is added. Linux and Windows get a predefined
About there from Tauri's default and macOS gets an empty Help, so without the
clearing the two platforms that already had one would have two. macOS keeps the
system About in its application menu, which belongs to the system.

The menu emits `menu://about` — the first Rust-to-frontend event in this
application, where every other exchange is the frontend asking and a command
answering. A command cannot carry this one: the menu is on the shell's side and
nothing in the WebView knows it was clicked. `core:default` already includes
`core:event:default`, so nothing was granted and `capabilities/default.json` did
not change. [ADR-079](docs/decisions.md#adr-079--the-about-dialog-is-ours-and-help-is-where-it-opens),
which reverses 1.3.9 and is why this is a minor rather than a patch.

## 1.3.9 - About in the Help menu, where macOS left it empty

Tauri's default menu puts About in the application menu on macOS and leaves Help
with nothing in it; on Linux and Windows it puts About *in Help*, because there
is no application menu to hold it. macOS is the one platform where opening Help
opens nothing, which is where the request came from.

The item is the platform's own About panel rather than a window of ours. It
already carries the name, the version stamped from `version.md` and the
copyright, and a dialog we drew would be one more thing to translate, style and
keep in step with a number it does not own.

It appends to the default menu rather than rebuilding one. The default carries
Edit with cut, copy, paste and select-all, and a WebView whose menu loses those
loses the shortcuts with them.

Compile-checked here; a menu is confirmed by opening it, on the installed build.

## 1.3.9 - the update screen says which version is running

*"Na tela de update é obrigatório mostrar a versão."* It was not there. The
banner announced the version being offered and the Settings panel offered to
check for one, and neither said what the application was. *Tura Notes update
1.3.6* above something already running 1.3.6 reads as a loop rather than as an
offer.

`env_report` gains it, read from the package rather than `CARGO_PKG_VERSION` —
the constant in `Cargo.toml` is the `0.0.0` placeholder, and a diagnostic that
confidently reports `0.0.0` is worse than one that reports nothing. The banner,
the Settings check and the Diagnostics list all show it; a failed read leaves the
line out rather than the panel.

`EnvReport` is the one IPC shape the frontend hand-writes, so the drift it
invites is now a test. Add a field in Rust and forget the TypeScript and it is
invisible; rename one and the frontend reads `undefined`, which React renders as
nothing — and a blank where the version should be is indistinguishable from a
screen that never had one, which is the complaint this answers. The Rust struct
and the TypeScript interface are compared by name through serde's camelCase, and
the version field is asserted by name as well, because both sides agreeing it is
absent would pass the comparison.

## 1.3.8 - the cloud deployment leaves the queue, verified from outside

The queue said, checked on the morning of 16/09/2026, that `tura.samirhv.com.br`
resolved and still answered 404 from the default virtual host, that nothing
listened on 8787 and that `notes-server` was not installed. All three have
stopped being true, and a queue that describes a state the world left behind is
worse than an empty one.

Verified from this machine rather than assumed: `/healthz` returns
`{"status":"ok"}`, and `/v1/workspaces` without a credential returns `401
{"error":"unauthorized"}` as `application/json`. The second one is the proof.
`/healthz` sits **behind** the trusted-proxy gate, so answering at all means the
front end is setting `X-Forwarded-Proto`; and `{"error":"unauthorized"}` in JSON
is this server's own error shape, where a default virtual host would have
returned HTML.

What that closes is the deployment, and only the deployment. Owner acceptance
stays in the queue, because acceptance is somebody using the thing and `curl` is
not somebody.

## 1.3.8 - a connection test that names the step that failed

*"Não está claro se está funcionando, e se não está funcionando, por quê."* The
panel could say what was still empty on this machine and nothing at all about
the server. The only way to find out whether the address, the credential and the
workspace were right was to close everything, press **Create pairing and
review**, and read one of three sentences.

Three, for about thirty causes. `Error::Invalid` stands for a bad URL, a path or
query on the origin, a workspace name with the wrong characters, a scope
starting with a dot, plain HTTP, a name resolving to a private address, too many
addresses, and four ways a trust anchor can be wrong. `Error::Denied` stands for
a credential file that is missing, relative, too large, group-readable or
unreadable, contents that are not a credential, a credential the server
rejected, a workspace name that does not match, a scope that does not match, and
a review credential. That is the right shape for a transport — it retries, and
it must not narrate what it found in a secret file — and the wrong shape for a
person asking whether the thing works.

**Test connection** is a seventh `sync_control_*` command and the only remote
call that runs with a workspace open, because it writes nothing. It takes the
address, the credential file and the private-address permission — deliberately
**not** a workspace name. The name is the one field the owner cannot know: the
credential decides it and the server is the only thing that can say it. So the
test reports it, fills the empty field, and reports a disagreement rather than
overwriting a field somebody typed.

Seven outcomes, one per thing to go and fix: `address`, `credential_file`,
`credential_shape`, `unreachable`, `refused`, `unexpected`, `granted`. The one
worth naming is `unexpected` — the name resolves, a web server answers, and what
answers is not this API. On a host that already serves eight other sites that is
the default virtual host, and until now it was indistinguishable from a bad
credential.

**Every check is the function `connect` calls.** `Endpoint::validate`'s address
half, the credential file checks, the address policy and `decode` were split out
and are now called from both, because a test that approves what the transport
refuses is worse than no test: it moves the search for the cause to somewhere
the cause is not. The refactor is behaviour-preserving — the crate's 77 tests
passed before the probe existed.

The frontend maps the outcomes through a `Record<SyncProbeOutcome, string>` over
the generated union, so a variant added in Rust fails the TypeScript build
instead of rendering its own key at the user, which is how `tree.newNote.prompt`
shipped. The keys inside it are literals, so `tools/i18n-keys.py` checks that
both languages have them.

## 1.3.7 - a received workspace stops outliving the workspace it belongs to

Found while fixing the update banner, on the same path and one step further
along. The Tauri shell holds the received-queue client's store in
`App.received`. `sync_open` sets it; **nothing ever set it back to `None`.** So
`Some` meant "a received workspace was opened at some point in this session",
while both readers were asking "is one open now".

`update_install` was one of those readers, and it refuses to restart while a
workspace is open. A session that opened a received workspace once could
therefore never install an update again — not by closing the received workspace,
not by closing every workspace, not by anything short of restarting the
application by hand. The dialog fixed above would have run its close flow
correctly and then been refused natively, with a message about a workspace that
was not open.

`sync_apply` was the other reader, and there the stale store was worse than a
refusal: it would have applied one workspace's received state into whichever
workspace happened to be open. The frontend never let it, because `ReceivedSync`
compares workspace ids before it offers the control — but that made the guard a
property of the caller rather than of the command.

The store now carries the `WorkspaceId` it was opened for, and both readers
compare it against what is open now. `update_install` needs no check of its own
any more: `sync_open` opens the workspace through the same service, so a live
received store implies an open workspace, which the existing refusal already
covers. The check that was deleted is the one that could not answer the question
it was asked.

## 1.3.7 - the update closes the workspace instead of asking the user to

The update banner could not be obeyed. It said *Close your workspace through the
normal save flow, then try again*, and its only button — **Install and restart** —
did nothing but say it again, because the one command that closes a workspace
lives in a menu in the sidebar footer that nobody reading an update dialog would
think to open. Every press produced the same sentence, which is exactly how it
was reported: the update never installs.

[ADR-074](docs/decisions.md#adr-074--signed-desktop-updates-with-explicit-installation)
puts the installation *after* the normal workspace-close flow. It never said the
user performs that flow, and now the button does: `install()` calls the same
`leave()` the workspace menu calls, so unsaved work still stops the close and is
still named in the question it asks, and declining still installs nothing. A
guard that states a rule and offers no way to obey it is not read as a guard.

The close is invisible across the restart — `restore_last_workspace` opens the
same workspace on the way back — and when the installation fails instead of
restarting, the workspace is reopened where it was. `update_install` never
returns on success, so reaching that line at all means the failure path, and
leaving somebody at the Welcome screen holding a failed update would be a second
failure caused by the first.

`update.closeWorkspace` now reports what happened rather than prescribing what to
do, because it is only reachable when the user declined the close.

Two of the three new tests fail against the old store, which is why they were
written that way round. The third — *installs nothing when the close is
declined* — passes against both, because that is the guarantee the change had to
keep rather than the behaviour it changed.

## 1.3.6 - say why the credential store is re-read on every request

A review raised `admin::load()` reparsing `tokens.json` per HTTP request as a
thing to improve. Measured rather than assumed: at the documented ceiling of
1024 credentials the file is 285 KB, and reading and parsing it costs well under
a millisecond — on a request that has already taken a permit from a semaphore of
eight, taken a file lock, and is about to do filesystem work. A real store is a
handful of devices and a few kilobytes.

**Declined, and the reasoning is now at the call site**, because the next person
to look will reach for the same cache. `token revoke` runs in a separate process
and `SERVER-0.5.md` promises it takes effect with no server restart. A cache
keeps that promise only while its invalidation is right, and the failure mode of
getting it wrong is a revoked credential that still works. Trading a correct
security control for microseconds is how that bug gets written.

Nothing else changed. An item closed by deciding against it is still closed, and
a decision nobody wrote down gets re-raised.

## 1.3.5 - the ts-rs warnings stop being the only thing standing between a wrong type and the frontend

Every `cargo clippy` prints ten `warning: failed to parse serde attribute` lines.
`ts-rs` cannot read `#[serde(transparent)]`, `try_from` or `into`, so it says so
and then generates TypeScript for the **Rust** shape rather than the wire shape.

They are harmless today: all three types that carry one of those attributes —
`SearchId`, `RelPath` and the `uuid_newtype!` ids — also carry an explicit
`#[ts(type = "…")]`, so the declarations are right. **The problem is the next
one.** A `#[serde(transparent)]` newtype added without the override is described
to the frontend as `{0: T}` while the wire carries a bare `T`, and nothing
fails: the types compile, the IPC works at runtime, and the declaration is
quietly wrong. The warning that would announce it arrives in the middle of ten
identical ones everybody has learned to scroll past — which is what a warning
nobody can act on costs, the attention of the one that matters.

`tools/ts-serde.py` asserts the pairing instead, so failing the gate becomes the
signal and the warnings can stay noise. It was run against the failure it exists
for — `SearchId` with its `#[ts(type)]` removed — and names the type, the file
and the line.

Found by a review in another session, which had already checked that all three
overrides are in place today.

## 1.3.4 - the five status words are five, and something checks

Golden rule 3 lists five: `ACTIVE`, `HISTORICAL`, `PROPOSED`, `DEPRECATED`,
`NOT ADOPTED`. `architecture-v1.md` declared a sixth — `SUPERSEDED` — and
`roadmap.md` declared its status in prose with no word in it at all. The three
drafts under `docs/history/` declared nothing; the folder's index says they are
superseded, which is true of the folder and not of a file opened directly.

None of that is ambiguous to a human reading carefully, and that is not what the
rule is for. It exists for one sentence: **a document with no declaration is
read as ACTIVE**. A planning draft nobody has built, read as the thing that was
built, is worse than a missing document, because it has the authority of being
written down.

`SUPERSEDED` becomes `HISTORICAL`, which means the same thing and is one of the
five — a sixth word for one file costs more than the word it saves. `roadmap.md`
gains `ACTIVE` in front of its prose, and each `history/` draft says what it is
on its own first lines.

`tools/doc-status.sh` joins the gate and checks the **vocabulary**, not only the
presence: a sixth word is the same failure one step along, a word the reader
interprets instead of looking up. First eight lines only — a status further down
is a status nobody reads before they have started believing the document. It was
run against both failures, a missing declaration and an unlisted word, and
catches each.

## 1.3.3 - ask whether the pinned versions are vulnerable, not whether they are old

`security.md` §10 names dependency maintenance as a control and nothing checked
it. Dependabot exists and covers five ecosystems, but it answers a different
question: it opens a pull request when a newer version exists, which is not the
same as saying the version pinned right now carries a known advisory.

`cargo audit --deny warnings` against the lockfile — the lockfile is what ships,
so the lockfile is what is audited — and `npm audit --audit-level=high` for the
frontend, in both `tools/check.sh` and CI. The frontend is clean today, which is
the cheap moment to add the step rather than the expensive one.

**`--audit-level=high` and not `low`**, deliberately: a moderate advisory in a
build-time dependency of a desktop application that opens no port is a queue
item, and a gate that goes red for one of those is a gate people learn to
override. A gate nobody overrides is worth more than a gate that catches more.

**CI runs it weekly as well as on push.** An advisory is published against code
that has not changed, so a check that runs only on our commits learns about it
whenever we happen to commit next. The rest of the workflow coming along on that
schedule is not waste — a suite that has not run in a fortnight is a suite whose
state nobody knows.

Locally a missing `cargo-audit` warns and names the one install command, the way
the Windows cross-check already does: refusing to run the rest of the gate over
an absent checker helps nobody.

CI also stops duplicating the i18n parity check in shell and runs
`tools/i18n-keys.py`, which resolves keys rather than comparing catalogues — the
weaker check is what let `tree.newNote.prompt` ship missing from both.

## 1.3.2 - a damaged journal declines the prune instead of crashing

`linear_payload_is_prunable` walked back from a note's head by indexing
`journal.revisions[&next]`, with no check and no cap. Two shapes broke it: a
parent naming a revision the vault does not hold panicked the command outright,
and two revisions naming each other looped for ever, growing the backward list
until the process died.

Neither is reachable over HTTP — `sync-prune` is an offline operator command and
ADR-063 keeps it that way, so this is robustness rather than surface. It is
worth fixing anyway for where it lands: **a damaged vault is exactly the state
someone runs a maintenance command in**, and a maintenance command that aborts
the process is worse than one that declines to prune. Declining is also the safe
direction, since it keeps the payload.

The lookup returns rather than indexes, and the walk is bounded by the number of
revisions — a linear chain cannot visit more than the journal holds, so anything
longer is a cycle. Both shapes are built and asserted.

Found by a review in another session.

## 1.3.1 - the rate budget follows the client instead of the proxy

The server charges 120 requests a minute to an address, before authentication,
to bound a flood that never presents a credential. Behind a proxy the address is
the proxy, so it became the budget of every device put together. Past three
active devices that is **tighter than the 60/min each credential already has**,
and one busy device locks the others out — the control hitting the wrong people
rather than failing open. It is live now, on the co-tenant deployment.

The budget is charged to the last `X-Forwarded-For` entry, and only the last.
Each hop appends the address it saw, so everything further left came from the
client and can say anything, including the address of a device it would like to
lock out. Reading the header is safe here for one reason: the peer has already
been checked to *be* the trusted proxy, so the header is something our proxy
appended rather than something a client sent.

`NOTES_SERVER_TRUSTED_HOPS` (default 1, maximum 8) covers a CDN in front of the
site's own front, which is this deployment. **It defaults low on purpose.**
Wrong low costs a shared bucket — what shipped before. Wrong high counts back
into an entry the client supplied and makes the budget forgeable. The two
mistakes are not the same size, so the default is the safe one and the unit file
carries the other commented out with the reason.

**nginx does not send `X-Forwarded-For` unless told to**, which would have made
this change do nothing there; the template now carries the line. Apache's
`mod_proxy` and Caddy append it themselves, and the Apache template says so
rather than leaving the reader to wonder what is missing.

Four cases: one device spending its budget leaves the second device's alone; a
client naming a victim in the header spends its own budget and not the victim's;
a second hop is counted when configured; and a header nothing can be made of
falls back to the shared bucket rather than to a refusal.

## 1.3.0 - the watcher stops holding the service mutex for 270 ms

The gate has had one failing test for a while — `starting_the_watcher_returns_immediately_and_walks_behind`
— and its assertion message was pointing at the wrong thing. It said "it is
walking the tree inline", and on macOS there is no walk: one handle covers the
subtree. Measured, the cost is **280 ms for a workspace with 0 directories and
281 ms for one with 3 600**. Constant, inside `FSEventStreamCreate` and the run
loop `notify` waits to have scheduled.

Constant is not free. `commands.rs` held `app.svc` across the call and the
frontend awaited it on workspace open, so every IPC command queued behind those
270 ms. That is precisely the hazard D-09 removed from Linux in 0.1c, left
intact on macOS because the reasoning stopped at "there is no walk here" — true
of handles, never true of time.

Creating the backend and installing the root watch now happen on the watcher's
own thread on every platform. `start_watch` returns at once.

**The design cost is real and is the interesting half.** `degraded` was known at
construction and is not any more: it moves into the counters beside `walking`,
`WatchProgress` carries it, and `watch_status()` reports it — which the
interface was already polling for coverage. `start_watch` therefore usually
returns `None`, meaning "no answer yet" rather than "this platform can watch".

**And there is now a window that did not exist.** A change made between
`start_watch` returning and the handle existing is not seen by the watcher. The
5 s poll and the scan on focus cover it — the same two mechanisms that already
cover a watch lost silently — so it costs latency and not a missed change. It is
why the two watcher tests in `reconcile.rs` now wait for `walking` to clear
before they write: a test that did not wait would be asserting the poll while
claiming to assert the watcher. Recorded as ADR-078, along with the two module
comments that were wrong about latency.

`Y`: `Watch::degraded` is a method now and `WatchProgress` gained a field.

The whole Rust suite passes, including the deep tests that gated this. The
"Release gate repairs" item leaves the queue.

## 1.2.0 - a rename stops being able to delete a file nobody asked it to

`LocalFs::rename` checked `b.exists()` and then called `fs::rename`, and
everything between the two was a window. `fs::rename` **replaces** the
destination on every platform — that is what POSIX `rename` and
`MOVEFILE_REPLACE_EXISTING` both mean — so anything that created `b` in that gap
had its bytes deleted, with no error raised anywhere.

That is not a theoretical race here. This product's premise is that other tools
write in that folder: a sync client that is now actually deployed, a `git
checkout`, a restore, Dropbox. The window is ordinary rather than adversarial,
and what it costs is a file the user wrote — ADR-001 failing silently, which is
the worst way for it to fail.

The operating system can say this in one call, and all four targets have a
spelling for it: `renameat2(RENAME_NOREPLACE)` on Linux and Android,
`renamex_np(RENAME_EXCL)` on macOS and iOS, and `MoveFileExW` with no
`MOVEFILE_REPLACE_EXISTING` on Windows — which is precisely the flag
`std::fs::rename` opts into. `create_new` thirty lines above had already
answered the same question for creation with `persist_noclobber`; this is the
rename half of it.

**The fallback is a decision.** `RENAME_NOREPLACE` is not implemented by every
filesystem — some network mounts and older overlay setups answer `EINVAL` — and
refusing there would break renaming on those volumes in order to protect against
a race. On that answer the code falls back to exactly what shipped before, so
those volumes are no worse off and every other one loses the window. Recorded as
ADR-077, along with the consequence that a Windows rename across volumes now
fails rather than silently becoming a copy.

The tests assert the primitive and not the race, and that is the point worth
keeping: asserting through the public `rename` passes against the broken code
too, because the pre-check catches the simple case. What removes the window is
the syscall refusing, so that is what is tested — it refuses and leaves the
destination's bytes, and it still renames when the destination is free. A guard
that refused everything would satisfy the first half alone.

`Y`, not `Z`: the `FileSystemAdapter` surface behaves differently on a
destination that exists.

Also gone: `TMP_COUNTER`, incremented on every atomic write and never read since
the temporary file stopped having a random name.

Found by a review in another session. Two of its findings were already fixed
here — the stray credential fixture and the guard against a suite writing
outside its temporary directory, both in 1.1.25 — and its reading of the queue's
"Release gate repairs" was right: one of the two named failures passes now, and
the item says which one is left and what it costs.

## 1.1.31 - a folder you can see, and put something into

Three faults in the explorer, and the first one is the reason the other two were
never found.

**`tree.newNote.prompt` was rendering as body text.** `t()` returns the key when
it does not resolve, so the New note dialog asked for a name under the label
`tree.newNote.prompt`. It and `tree.newFolder.prompt` were used by
`ExplorerToolbar` and defined in neither language. The gate checked that the two
locales covered the SAME keys, which they did — both were missing it equally.
`tools/i18n-keys.py` now resolves every literal `t("…")` against both, and
replaces the parity check rather than joining it. Its regex carries a lookbehind
worth the line it costs: without one, `closest("a")` and `keepDraft("conflict")`
match, and a checker that cries wolf is a checker that gets skipped.

**A folder could be expanded and could not be put into.** `create_note` has
taken a directory since 0.1a, and the only interface reaching it was the
toolbar's two buttons, which always pass the workspace root. So the capability
existed, the folder was inert, and nothing said where a new note would land — it
reads as a folder that does not work rather than one the interface forgot.
A directory's context menu now offers **New note in {folder}** and **New folder
in {folder}**, creating in that folder; the toolbar's dialogs say they create at
the root and where to go instead.

**And a folder did not look like one.** The row drew `▸` for a directory, `•`
for a note and `·` for any other file — three characters a few pixels apart,
which asks the reader to learn a legend before they can tell a folder from a
file. Folders are drawn as folders, open when open, notes as documents, and a
file the core does not consider a note is drawn faint: present, and not offered.

`Tree.test.tsx` is new — the component had no suite. Three cases: the folder
menu creates in the folder and not in the root, a note's menu does not offer it,
and the two kinds draw different icons. 96 frontend tests pass.

## 1.1.30 - the context menu stops looking like a document

A screenshot of the explorer's right-click menu had every item highlighted at
once — Rename, Move to, Duplicate and Delete all wearing a selection colour. Not
a hover state: the highlight hugged the words rather than filling the rows,
because it was **text selection**. `styles.css` set `user-select` on exactly two
elements, both of them line numbers in the diff view, so a stray selection
anywhere painted the labels of the chrome. No native menu, tab strip or tree row
on this platform selects, and that is most of what made the menu look wrong —
not any of its colours.

`.menu`, `.menu-item`, `.rail`, `.tabbar`, `.statusbar` and `.row-wrap` no
longer select. The editor, the preview and every input are untouched: those are
the document.

**And `.menu` had two rule blocks**, which is not a style question. The later
wins on what it sets and the earlier survives on what it does not, so the menu
rendered as a mix nobody designed: geometry from the live block, `display:flex`
and a 2px gap between items from a block written for markup that no longer
exists, and — by specificity — that dead block's `padding: 5px 8px` and
`border-radius: 4px` beating the live `6px 8px` and `5px`.

It was not dead enough to simply delete. `.menu button.danger` at (0,2,1) was
the only rule giving Delete its colour, and nothing in the live block replaced
it; removing the old block without noticing would have quietly turned the
destructive item into ordinary text. It moves to `.menu-item.danger`.

Two guards in `tools/check.sh`, because both failures are invisible in a passing
build: `.menu` must have exactly one rule block, and the chrome must still carry
its `user-select`. 93 frontend tests pass and the contrast gate is unchanged at
42 pairs.

## 1.1.29 - the downloadable file loses the space the application keeps

The bundler names artefacts after `productName`, and that name has a space in
it, so the first published release put this in the updater feed:

    .../1.1.27-darwin-aarch64-app-8758989e-Tura%20Notes.app.tar.gz

A space in a released filename is `%20` in every URL that points at it and a
word boundary in every script that has not been written carefully. ADR-071
exists because one of those scripts was not: the Arch job split a path on
whitespace and ended up asserting against a file belonging to another package.

`tools/name-bundles.sh` takes the spaces out, on both pipelines, immediately
after the bundler and before anything hashes, signs, records or publishes the
name — `TuraNotes_1.1.29_aarch64.dmg`, and the same for .deb, .AppImage and
.rpm.

**What it does not rename is the point.** `Tura Notes.app`, the Debian package
name, `br.com.samirhv.notes` and `Tura Notes.desktop` are installed identities,
frozen by ADR-069: rename one and the next release installs *beside* the
previous one instead of over it. The helper touches regular files only, so the
application bundle — a directory — is out of reach by construction rather than
by remembering. The `.app` inside the updater tarball keeps its name for the
same reason; only the tarball around it changes.

`productName` was the other way to do this and is the wrong one: it is what
gives all four of those their names.

Four cases. The Linux suite asserts the built package carries no space and that
its checksum sidecar names the renamed file — the sidecar is written after the
rename, so it agrees with what gets published. The macOS suite asserts the
rename precedes the sidecar, the updater payload and the publication, and that
the application bundle's name survives it.

Feeds already published are unaffected: each entry carries its own payload URL,
and the next publication writes a new one.

## 1.1.28 - the deploy warns about the vhost instead of overwriting half of it

1.1.27 reinstalled `apache-tura.conf` whenever it differed from the repository's
copy. That is wrong on any host where the certificate came from
`certbot --apache`, which is to say the host it was written for.

Certbot **clones** the HTTP vhost into `<name>-le-ssl.conf` at issuance, and it
is the clone that serves 443. Reinstalling the original therefore updates the
half almost nobody reaches and leaves TLS running the old directives — silently,
with a deploy that reports success. Half a configuration updated is worse than
none, because nobody suspects it. Certbot also edits the HTTP vhost when it
configures a redirect, so the overwrite would delete that edit on the next
deploy, and the site would quietly stop redirecting.

The script now compares and says so, naming why the update is manual, and does
not touch Apache at all — no install, no configtest, no reload. The suite
asserts the absence rather than the ordering it asserted before: no
`systemctl reload apache2`, no `restart`, no `a2ensite`, and the comparison
still there so the warning cannot be dropped along with the write.

The unit file and the credential wrapper are still installed automatically.
Nothing else owns those two.

## 1.1.27 - a deploy script for the server, and a checkout the orchestrator leaves alone

The deployment host runs an orchestrator that executes every
`/srv/www/*/deploy.sh` it finds. The Tura checkout had been put there, and the
root of this repository has a `deploy.sh` — the desktop packaging entry point
(ADR-072). So the fleet deploy ran the Tura build pipeline on the production web
server. It failed, loudly, on `Missing prerequisite: rustc`, which is the good
version of that outcome: on a machine with a Rust toolchain it would have
compiled.

Two names, one meaning each. `server/cotenant/deploy-server.sh` is the server
deploy, and the checkout moves one level down — `/srv/www/tura.samirhv.com.br/`
holds a `deploy.sh` symlink into `repo/server/cotenant/`, and the scanner, which
walks one level, sees the symlink and nothing else.

What the script does is narrower than it looks. It reinstalls the unit, the
vhost and the credential wrapper **only when their contents differ**, compared
with `cmp` rather than inferred from the commit — restarting a service that
holds notes because of a commit that did not touch it is cost with nothing on
the other side. It installs a binary only when the release line moves, deriving
that release from `version.md` as `X.Y.0`, because assets are published on minor
bumps; deriving instead of asking spends none of the sixty GitHub API calls an
hour that this host shares with the site's release monitor.

**It never writes into the data directory**, and the suite asserts it: the notes
are there, and a deploy that touches them is a deploy that eventually loses
someone's notes. Backup stays separate and explicit.

Three more properties are pinned rather than trusted, each because its failure
is silent or expensive: the release derivation against five versions, the
checksum verified before anything reaches `/usr/local/bin` (a truncated tarball
installs a binary that exists and does not execute), and the Apache reload gated
on a configtest — that Apache serves eight other sites, and a bad vhost takes
all of them down.

It copies itself to `/run` and re-executes before pulling, the same guard the
site's deploy carries and for the same reason: the script is inside the
repository it updates, and bash reads a script as it runs.

## 1.1.26 - the pairing panel says what is missing instead of going grey

The first person to pair against a real server filled in the credential file and
the server address, and nothing happened. Not an error — nothing. The button
stayed grey, and there was no way to find out which of its six preconditions was
unmet.

Six, and it stated none of them: five fields and a closed workspace. The notice
about the workspace existed, but at the bottom of the panel and worded for a
different moment ("close the workspace to review identities or apply received
files"), so it read as a note about later rather than the reason for now. The
panel now lists what is still needed, by the label of the field that supplies
it, and the list disappears as the fields fill. "Disabled" is an answer to a
question the person has not been allowed to ask yet.

**A pairing that worked also said nothing**, which is the same failure from the
other side: `task` clears the message and writes one only on failure, so success
was indistinguishable from a button that did nothing. The phase in the summary
does move, but on the next poll, up to fifteen seconds later. It says so now,
immediately.

The `Reconnect existing queue` button also gains the busy guard its neighbour
had — it could be pressed during an in-flight pairing.

Three cases: the missing list names the empty fields and clears as they fill, an
open workspace appears in that list by name, and a successful pairing is
reported. 93 frontend tests pass; the contrast gate covers the hint's colours
already, which is why it uses existing tokens.

## 1.1.25 - stop the credential suite writing into the checkout

1.1.23 committed a file called `read,create,update,move,delete`, sixteen bytes,
at the root of the repository. It surfaced in a fresh clone on the deployment
host, in an `ls` next to the real files, which is the only place a name like
that is going to be noticed.

It is the fixture string `the-secret-bytes` and not a credential — no secret
was published — but the way it got there is worth the entry. The first draft of
the wrapper suite had its fake CLI write to `$6` instead of `$7`, and `$6` in
`token create LABEL WORKSPACE . PERMISSIONS OUTPUT` is the permissions list. The
fake ran with the repository as its working directory, so it created a file
named after that argument, and `git add -A` swept it in. The test was corrected
the same hour; the file it had already left behind was not, because a passing
suite says nothing about what it wrote on the way.

Two changes, and the file is the smaller one. The suite now runs the wrapper
with its temporary directory as the working directory, so a relative write
cannot reach the checkout at all. And it snapshots the repository root before
and after and asserts they match — the guard for the class rather than for the
instance, because the next stray write will not be this one and will be just as
invisible in a green run.

## 1.1.24 - remove the watcher probe a blanket add swept into the tree

`crates/notes-fs/tests/probe_watch.rs` was a throwaway measurement written
during a review to find out where `start_watch` spends its time on macOS. It
was never meant to be committed; a blanket `git add` in the next commit picked
it up and 1.1.23 published it.

It is deleted rather than kept, because what it measured belongs in the record
and not in the suite: `notify`'s FSEvents backend costs a **flat ~270 ms**
inside `Watcher::watch`, on an empty directory and on 3 600 directories alike —
280 ms for zero directories, 281 ms for 3 600. The cost is `FSEventStreamCreate`
plus the run-loop thread that `run()` blocks on until it is scheduled, and it is
constant in the size of the tree.

That number is the diagnosis for the `deep.rs` failure the queue carries, and it
contradicts the message the assertion prints: `start_watch` is not "walking the
tree inline" on macOS — there is no walk, and the same 270 ms is paid for a
workspace with nothing in it. The finding goes to the queue item; the file that
produced it does not belong in `cargo test`.

The stray 16-byte file at the repository root from the same commit is left
untouched deliberately — reading it was refused as credential material, and a
file nobody has read is not a file to delete on a guess.

## 1.1.23 - a credential wrapper a web administration screen can actually call

The site on the publication host is getting a screen that creates and revokes
sync credentials, so enrolling a device becomes downloading a file rather than
opening an ssh session. That screen runs as `www-data`, and the obvious way to
let it reach the CLI does not work.

`/var/lib/notes-server` is 0700 and owned by `notes`, so the web user cannot run
`notes-server` at all. Granting it `(notes) NOPASSWD: notes-server token create
*` gets past that and into the second half of the problem: `token create` writes
the secret to a **new** file at mode 0600 owned by whoever ran it, which the web
user then cannot read. The sudoers line buys a file nobody can open.

`server/cotenant/tura-credential` is the answer: it returns the secret over the
pipe, removes the file whatever happens next, sets the `NOTES_SERVER_DATA` that
sudo strips, and validates its own arguments. That last part is the reason it
is a script rather than a wildcard — the caller is a web application, so "the
caller validated it" is not a property this side may assume. The grant becomes
one reviewed script with no path argument, and the web user cannot choose where
a secret is written.

The permission list is spelled out rather than matched: a pattern accepting
"anything comma-separated and lowercase" also accepts a permission invented
later, and that failure is a credential quietly holding more than the screen
offered. Scope is always the whole workspace, because a flag no interface sets
is a flag that gets set wrong.

Eleven refusals are asserted against a fake CLI — a label carrying a shell
metacharacter, an uppercase workspace, two unknown permissions, wrong arity in
both directions, a malformed id, an unknown subcommand and no subcommand — plus
that a refused call never reaches the CLI, and that the secret file does not
outlive the call. `mktemp` takes a full template, because BSD appends its own
suffix to a `-t` prefix and GNU deprecates the flag: one line, two meanings, and
this script runs on Linux while its tests run here.

## 1.1.22 - the Apache template stops hand-writing a TLS vhost

The publication host turns out to be the deployment host too: Debian 13, x86_64,
**Apache** with more than eight sites and `certbot --apache`, which is visible in
the `-le-ssl.conf` files beside every `.conf` in `sites-enabled`. That convention
matters, because `apache-tura.conf` shipped a hand-written `<VirtualHost *:443>`
naming a certificate under `/etc/letsencrypt/live/`.

**On that host, enabling it would have taken the other sites down.** Apache
refuses to start when a vhost names an `SSLCertificateFile` that is not on disk,
and the certificate does not exist until certbot has run — which it cannot do
until the HTTP vhost is enabled. The template was a deadlock whose failure mode
is not "the new site does not work" but "samirhv.com.br, shvia.org and six
others stop answering", which is the one kind of mistake a co-tenant deployment
must not make.

The template is HTTP-only now, with the three load-bearing directives and an
exclusion so `/.well-known/acme-challenge/` is served from disk instead of being
proxied into the notes server. `certbot --apache` clones it into the TLS vhost
once the certificate exists. The header says what to do instead if you issue
certificates another way, and repeats the Cloudflare caveat: HTTP-01 through a
proxied record is answered by the CDN, so the record goes DNS-only for the
issuance.

`server/tests/cotenant.py` asserts the absence — no `<VirtualHost` line naming
`:443`, and the ACME path excluded from the proxy. It matches directives rather
than text, because the comment explaining why there is no TLS vhost necessarily
contains the thing it is warning about, and the first version of the assertion
failed on its own documentation.

The queue carries the ordered sequence for this host, with the trap named.

## 1.1.21 - let the remote sudo ask for its password

The first real publication got through the build, the notarisation, the
staple, the preflight and a verified 6 MB upload, and then stopped on
`sudo: a terminal is required to read the password`. `ssh host "cmd"` allocates
no terminal, and `sudo` will not prompt into one that does not exist. The ingest
runs `sudo -u www-data php artisan files:add` because artisan writes into
`storage/`, so it has always needed this and has never had it — the step had
simply never run.

`ssh -t` on the two calls that use sudo: the ingest in both pipelines, and the
feed install in `tools/updater-release.py`. The calls that do not use sudo keep
their default, because a pty there only mangles the output they are parsed for.

**The pipe had to go with it, and that is the half worth writing down.** The
ingest's output was indented with `| sed 's/^/      /'`. A password prompt
carries no newline, and sed reads a line at a time, so it would hold
`Password:` until something ended the line — the build sits there looking hung,
with nothing on screen to type into, which is a worse failure than the one being
fixed because it looks like a different problem. Six spaces of indentation are
not worth a prompt nobody can see.

Failing the ingest now prints the one-line sudoers rule that makes it stop
asking, which is what an unattended release wants, and says where the uploaded
file is still staged. `docs/runbook.md` carries the rule for both commands and
the warning against a blanket `NOPASSWD: ALL`.

Two regression cases. The updater suite asserts that every sudo call carries
`-t` and that no other call does; the build-script suite asserts the same of
both pipelines' ingest lines — including that the ingest is one `ssh` call, so
re-piping it fails the gate.

## 1.1.20 - write the self-hosting guide for the person who will run the server

Pointing the app at your own server has been possible since the 0.6 pairing
panel shipped, and there has been nowhere to send someone who wanted to. What
existed was `SERVER-0.5.md`, which is a contract: routes, limits, peer checks,
backup restrictions. Correct, and not a route through itself — it never says
which of three deployments to pick, never names a field on the screen, and opens
by explaining what the process is rather than what it is for.

`docs/SELF-HOSTING.md` is the route: what you get and what you do not, what you
need, five steps, and the failures that actually happen. One recommended path
end to end — Compose on a host with both ports free — with the co-tenant and
tailnet deployments as short sections that say what each is *for* and link to
the contract. The pairing panel is described by the labels on the screen,
including the one that has to be right: the mode, which is upload, download or
reconcile, and means three different things about what the two sides already
hold.

Three things it says that the contract states without emphasising, and that a
person deciding to self-host has to read before they decide: **there is no
end-to-end encryption and the server reads its own notes**; **one credential per
device**, because two devices sharing one cannot be told apart and revoking the
lost one cuts off the kept one; and **sync is not a backup** — it copies your
mistakes to the other machine promptly and correctly.

It stays English, like the rest of the repository. The Portuguese reader is
served by product copy on the site, which is where product copy lives; the guide
here is the contract's route and the thing the site's copy is written from.

`tools/tests/test_selfhosting_doc.py` keeps it honest. Every on-screen label the
guide tells a reader to look for is checked from both ends — it must still be a
string the app ships, and it must still appear in the guide — so renaming a
field fails the gate instead of stranding a reader in front of a panel that does
not say what they were told. The transfer interval bounds are read off the
control, and the `token create` argument order off the server's own usage line,
because a swapped workspace and scope produces a credential that authenticates
and reaches nothing. Five cases.

## 1.1.19 - unstamp the tree before asking whether it changed during the build

A signed, notarised, stapled 1.1.17 DMG was refused with "sources changed during
the build; retry before publishing", and nothing had changed. The guard compares
`build-cache.py fingerprint` against the `SOURCE_HASH` taken before the build —
but `tools/stamp-version.sh` writes the version into
`apps/notes-app/src-tauri/tauri.conf.json`, that file is under one of the
fingerprint's INPUTS, and `SOURCE_HASH` is read *before* stamping while the
comparison was made *while still stamped*. Two different files, two different
hashes. **The guard therefore fired on every macOS build that actually
compiled**, after the notarisation round-trip, and the build it refused to
record was correct every time.

Two things hid it. The reuse path skips the entire block, so a second run of an
unchanged version never reaches the check. And no macOS build has ever been
published, so the failure had nowhere to become visible — the DMG was produced,
signed and stapled, and only the bookkeeping step said no.

`tools/build-linux.sh` restores the placeholder on the line before its own
check, and has since 1.0.3. `build-local.sh` now does the same, immediately
after `tauri build` rather than only in the exit trap, which also returns the
tree to its committed state sooner. Same asymmetry as the publication ordering
in 1.1.14, same fix: do what the other platform already does.

`tools/tests/test_publish_preflight.py` becomes `test_build_local.py`, because
it now covers two unrelated things that share a cause — both bugs lived where
they did because a full macOS build is expensive to fake. One new test stamps
the real tree, asserts the fingerprint moves, and restores it; a second asserts
the restore precedes the comparison in the script, which is an ordering and
cannot be checked by running the parts. Eight cases pass.

## 1.1.18 - confirm the publication path and say where the download link comes from

`ssh b3sys@100.64.100.125 test -f /srv/www/samirhv.com.br/samirhv/artisan`
succeeds. **The path was never wrong** — the site's own `deploy.sh` puts the
Laravel application at exactly that address, and `docs/AI-MEMORY.md` on that
repository has been calling `artisan` there by its full path all along. The host
was wrong, for six releases, and a wrong host reports itself as a missing path.
That is why 1.1.14's preflight prints the host it asked as well as the path it
asked for; it is also why this note had survived since 1.1.0 asking someone to
confirm a directory that was already correct.

So nothing stands between here and a published release except the act: a signed,
notarised build, `--publish`, and the feed read back from samirhv.com.br.

**The download link on the site is data, not code.** `samirhv.com.br/p/tura-notes`
already renders tabs per operating system, groups by version with the newest
expanded, detects the visitor's platform to recommend a build, and counts each
download through `/d/{file}`. It shows "Em preparação" because `ProjectFile` has
no rows for that project, and `php artisan files:add` — which is the second half
of `--publish` — is what creates them. The `.dmg` will land under macOS with the
right architecture without anyone configuring it: the site infers both from the
filename, and Tauri's `Tura Notes_<version>_<arch>.dmg` carries both.

Nothing in the site repository needs to change for the link to appear, which is
the useful half of this entry: the work is one publication, not a feature.

## 1.1.17 - publish to the machine that actually answers for samirhv.com.br

`--publish` has pointed at `b3sys@100.64.100.242` since 1.0.4 and that is a
different machine: a different ed25519 host key, and `shvia-site` rather than
the host serving samirhv.com.br. `docs/updater.md` recorded the symptom in 1.1.0
— "the private host responds, but `/srv/www/samirhv.com.br/samirhv` does not
exist there" — which reads like a wrong path and was a wrong host. The default
is now `b3sys@100.64.100.125`, the machine that answers for both shvia.org and
samirhv.com.br.

**That also answers whether the download page and auto-update still work.** The
updater endpoint is compiled into every build — `plugins.updater.endpoints` in
`tauri.conf.json`, `https://samirhv.com.br/updates/tura-notes/…` — so it is
fixed at build time and an installed application cannot be told to look
elsewhere. The upload host does not appear in it: publication works from any
machine to any path, as long as the bytes land somewhere that URL serves them.
`.125` is that machine, so nothing needs redirecting. And the combination is
enforced rather than trusted: `tools/updater-release.py` fetches the feed back
from `TURA_PUBLIC_BASE`, compares it byte for byte with what it generated and
re-downloads the payload to check its hash, so uploading to a host that serves
a different domain fails the publish instead of leaving a feed nobody reads.

Moving the feed to `tura.samirhv.com.br` would mean editing `endpoints` and
rebuilding, and only later builds would follow it — free today because nothing
has been published, and not free afterwards. It is also unnecessary.

`tura.samirhv.com.br` exists in DNS and **answers from the server's default
vhost, which is a Matomo instance**, because no vhost claims the name yet. The
templates now carry that name instead of a placeholder, and
`server/cotenant/apache-tura.conf` joins them, because the host may be running
Apache rather than nginx. The suite asserts its directives like the others'.

The name also resolves to Cloudflare rather than to the host, and
`docs/SERVER-0.5.md` now says what that costs. `X-Forwarded-Proto: https` is an
assertion the front makes, not something it observes: under Cloudflare's
Flexible mode the CDN-to-origin hop is plain HTTP and the server is told `https`
anyway, then sends HSTS on the strength of it. Full (strict), or a DNS-only
record. TLS terminating at the CDN also means the CDN sees the note bytes, which
is a second party where the design had one.

## 1.1.16 - record the reachability the cloud notes will be paired against

ADR-076 left one thing open and named the cost of leaving it open: the sync
client treats `100.64.0.0/10` as private, so a tailnet name needs
`--allow-private` at pairing and a public name needs nothing, and changing the
answer afterwards means re-pairing every device. The owner chose the public
name — `notes.samirhv.com.br` at the public address, ACME certificate, no flag.

Written into the ADR, into SERVER-0.5's reachability table, into the queue item
so the deployment does not re-open it, and into ACCEPTANCE-0.5 as the one owner
check this mode adds: 8787 on 127.0.0.1 only, the public name answering over
TLS, and the same request without `X-Forwarded-Proto: https` refused. That
header is what the whole arrangement rests on and it lives in a file the owner
edits, which is the definition of a thing to verify rather than assume.

A public name makes the credential the entire boundary — the server can read its
notes and there is no end-to-end encryption — so the acceptance text says what
follows from that: one credential per device, only the permissions that device
needs, and revoke rather than rotate when one is lost.

The publication host stays `b3sys@100.64.100.242` by the owner's call; what
1.1.14's preflight has to establish there is the application path, not the host.

## 1.1.15 - run the notes server on the host that already serves the site

Storing the `.md` files in the cloud has had an implementation since 0.18.0 and
no deployment, and the missing piece was not code. `server/compose.yml` assumes
the host is the server's: Caddy binds 80 and 443 and reaches `notes-server` on a
private Docker address nothing else can. The host this project actually has is
the one already serving samirhv.com.br — the same machine whose download service
`--publish` ingests into — and it has neither port to give. A second machine to
avoid sharing one is a machine to pay for, patch and back up.

`server/cotenant/` is the second deployment: the native binary on loopback under
systemd, with whatever already terminates TLS there proxying one name to it. A
unit, an nginx `server` block and a Caddy site block, all templates. The server
did not change — `NOTES_SERVER_BIND` and `NOTES_SERVER_TRUSTED_PROXY` already
described exactly this, which is also why nothing had ever exercised it.

The container was the obvious alternative and it does not work: Docker rewrites
the source address of a published port, so a container reached at
`127.0.0.1:8787` sees the bridge gateway as its peer. `NOTES_SERVER_TRUSTED_PROXY`
would have to name an address that changes with the network, and naming it
wrongly fails closed on every request. The native process has no such gap.

**Three properties of this mode are invisible until they fail in production, so
`server/tests/cotenant.py` runs a real process and asserts each.** `/healthz` is
checked *after* the proxy gate, so a plain `curl http://127.0.0.1:8787/healthz`
returns 403 on a server that is working — the probe an operator would reach for
to decide whether the server or the proxy is at fault is the one that lies.
`Origin` is refused outright, so a front that passes a browser's through turns
real requests into 403s. And nginx's 1 MiB body default refuses an attachment
bundle before the server sees it, with an error page that names nginx. The suite
also asserts that a created note lands as an ordinary file in
`workspaces/<name>/` — ADR-001 on the server side — and that the three templates
still carry the directives the assertions depend on, so dropping one fails the
gate instead of production. It joins `tools/check.sh`.

The reachability choice is recorded because it is not reversible without
re-pairing: `notes-sync-client` treats `100.64.0.0/10` as private, so a tailnet
name needs `--allow-private` while a public name needs nothing. A phone off the
tailnet is the case that decides it. Recorded as ADR-076; the queue now carries
the deployment itself, which is DNS, a certificate and a running process, and
none of those exist yet.

## 1.1.14 - ask the download service whether it exists before publishing to it

`--publish` had never run. `docs/updater.md` has carried the reason since 1.1.0
— "the private host responds, but `/srv/www/samirhv.com.br/samirhv` does not
exist there" — and that sentence was the only place it was written down, which
is why it stayed true: nothing in the pipeline asked. `TURA_PUBLISH_APP` is a
written-down guess, and the first thing that touched it was a `cd` inside the
ingest, after the build, after a 20 MB upload, reporting `cd: no such file or
directory`. That message is accurate and names neither the path it wanted nor
the way to find the right one.

Both pipelines now ask first: one `ssh … test -f <app>/artisan`, before the
build on Linux and before the upload on macOS. A missing artisan prints the
command that lists the candidate directories and the variable to set; an
unreachable host says that instead, because exit 255 is ssh's own failure and
not an answer about the path. A wrong destination now costs a second.

**macOS also ingested before it verified, and that order publishes the failure
it was written to catch.** The read-back exists because a truncated `scp` leaves
a file that exists, that `files:add` ingests happily and that the downloads page
links — it fails only in the user's browser. Verifying afterwards finds it once
it is already on the page, and the script then exits non-zero over a release
that is live and broken. `tools/build-linux.sh` verified before ingesting from
the day it was written in 1.0.3; macOS did not, and the two now agree. On a
mismatch the staged copy is removed and nothing is ingested.

Every remote argument on the macOS side is quoted with `shlex.quote` the way
Linux has quoted since 1.0.3, and the host, staging and application paths are
validated against the same patterns on both sides — `--dest` and the five
`TURA_*` variables all reach a remote POSIX shell. The header comment claiming
"one password — a single scp connection, then a single ssh call" described a
flow that already made four connections; it now describes the four steps.

Nine new cases, all passing: three in the Linux suite (a missing service refuses
before npm runs, an unreachable host is named as such, and a non-plain
application path is refused) and a new `tools/tests/test_publish_preflight.py`
with six that extract the two new functions from `build-local.sh` itself, so a
rename fails the suite instead of quietly testing nothing. It is wired into
`tools/check.sh`. The live publication is still unperformed: this release makes
the pipeline able to say which host and which path are wrong, not which are
right.

## 1.1.13 - cover the per-IP request budget, which no test reached

The server enforces two rate limits and only one of them was tested.
`rate_limit_bounds_authenticated_requests` sends sixty requests, asserts the
sixty-first is refused, and stops there — that is the 60/min a credential gets.
The 120/min an address gets had no test at all, and it is the harder of the two
to reason about: it is charged before authentication, so it counts requests that
never present a credential, and holding a second credential does not divide it.

That gap was not hypothetical. Removing the smoke suite's rate-limit waits in
1.1.9 failed on exactly this limit, and the reason it took instrumentation to
see is that no test described the behavior anywhere.

The new test spends the budget through `/healthz`, which answers after the
address check and before the credential one, so 120 requests land on the per-IP
bucket while the per-token bucket stays at zero. The 121st is refused with
`retry-after`. It then mints a credential that has spent nothing and shows it is
refused too, because the bucket that refuses it was emptied before any
credential was read.

Both halves were mutation-checked. Raising the ceiling to 200, and deleting the
pre-authentication check outright, each make the new test fail — and each leave
`rate_limit_bounds_authenticated_requests` passing, which is the measurement of
what was uncovered.

## 1.1.12 - cover the Arch package the installer globs were missing

1.1.10 ignored `*.deb`, `*.AppImage` and `*.rpm`, and justified scoping the group
by format with the claim that nothing in this repository writes an installer
outside `target/`. That claim was false, and it was false about the one installer
format the group did not list. `makepkg` builds the Arch package inside
`packaging/aur/notes-bin/`, which is not under `target/`;
`.github/workflows/build.yml` installs it with
`pacman -U packaging/aur/notes-bin/*.pkg.tar.zst`, and `docs/runbook.md` runs the
same build. `git check-ignore` confirmed the result was untracked and unignored.

The existing block above it was written for exactly this workflow — it already
covers `PKGBUILD` and the source tarball `gen-pkgbuild.sh` copies in for a local
build — and simply stopped short of what the build produces. `*.pkg.tar.zst`
joins the installer group, and `makepkg`'s `src/` and `pkg/` working directories
join the block that anticipated the local build.

The scoping decision itself stands, and this accident is the argument for it: a
rule scoped to `apps/notes-app/` would have guarded one directory and missed
`packaging/aur/`, and the reverse would have missed the `.deb`. ADR-011's
paragraph carried the same false sentence and is corrected rather than deleted,
so the record shows what the reasoning was and where it was wrong.

Checked before committing, because the previous pattern choice was not: feeding
every tracked path to `git check-ignore` matches nothing. No file leaves a fresh
clone, on any platform.

## 1.1.11 - make the Linux build survive a pull it cannot fast-forward

`build-local.sh` has said since it was written that the pull before a build
"never fails the build — offline, dirty tree or a diverged branch only produce a
warning", because a build that refuses to run when the network is down is worse
than one that tells you it used the local tree. On Linux that was not true.
`build-local.sh` execs `tools/build-linux.sh` before any of it applies, and what
that script ran was a bare `git pull --ff-only` under `set -e`: an offline
machine, a detached HEAD or a diverged branch aborted the build outright, and
the header a reader meets first described the other platform.

The Linux path now performs the same three-way sync: `--skip-git-pull` skips the
step, a directory that is not a git checkout is reported and skipped, and a pull
that cannot fast-forward warns on stderr and builds what is checked out.
`--ff-only` still never creates a merge, so nothing about what gets built is
loosened — only what happens when the sync itself cannot complete.

`test_failed_pull_stops_before_stamping` asserted the behavior that changed and
now asserts the new one, renamed to match. It fakes a `git` that fails only for
`pull`, because one failing at everything takes the not-a-checkout branch and
never reaches the pull it means to test — the first version of the test passed
for that wrong reason. A second case covers the not-a-checkout branch itself.
Both fail against the previous script with the build aborting on 17. Twelve
orchestration tests pass.

> **Corrected at 1.6.2.** The last sentence of the paragraph above is wrong. The
> earlier test passed for the right reason: the script it was written against
> made exactly one `git` call — the pull itself — so a `git` faked to fail at
> everything reached that call and the build aborted, which is what the test
> asserted. The not-a-checkout branch that makes a blanket fake useless arrived
> with this same change, so the selective fake was a consequence of the new
> script, not a repair of an old mistake. Nothing else in this entry is
> affected, and the text above is left exactly as it was written, because this
> file is not rewritten.

## 1.1.10 - untrack the installer that was committed into the app directory

`apps/notes-app/notes_0.11.11_amd64.deb` was 4.2 MB of build output tracked in
git. It arrived at 0.12.0, in a commit about attaching artifacts to a minor bump,
and stayed through a hundred versions after that practice moved to GitHub
Releases and the download service. It is untracked now and stays on disk; the
blob remains in history, which is what history is for.

The `.gitignore` header forbids a new line without an ADR, so ADR-011 records
the coverage rather than the line arriving unargued. This is not a new exception:
an installer passes ADR-011's existing test without strain — `./build-local.sh`
produces it, from sources here, and reproducing it is running that command.

The pattern is scoped by format, not by path, and checking first is what decided
that. Nothing in this repository writes an installer outside `target/`: Tauri
bundles land in `target/local-linux/<host>/release/bundle/<format>/`, already
covered. So `apps/notes-app/*.deb` would guard a directory nobody writes to and
would miss the same accident one directory over. `*.deb`, `*.AppImage` and
`*.rpm` are the three formats one `--bundles` run produces, and none of them is
ever source. No tracked file other than that one matched them.

## 1.1.9 - restart the smoke server for a fresh rate window instead of waiting

Two `time.sleep(61)` calls cost 122 seconds of every gate run. They were waiting
out the rate limiter's window, and the comment beside them was right that
weakening production limits was not the answer. Restarting the server is: the
limiter's buckets are a `HashMap` built in `Server::new` and held in memory for
the life of the process, so a restart empties them while every limit stays
exactly as production runs it.

A credential per phase cannot do this job, which is worth recording because it
is the obvious idea. The per-IP bucket is checked *before* authentication, and
every request in this suite — urllib's and every `notes-sync-client`
subprocess's — arrives from the same loopback address, so one 120/min bucket
covers all of them and no number of credentials divides it. Measured: ~270
authenticated requests overall, of which the first two phases alone are ~145
inside three seconds.

Both paths restart now. The native one follows the pattern already in the file;
the compose one had no restart at all, which mattered because CI runs
`--compose`. It uses `docker compose restart notes-server`, which reuses the
same container. Verified against the running stack rather than assumed: `/data`
is a named volume and survives, while `/tmp` is a tmpfs on a `read_only: true`
container and does **not** survive even a plain restart — a recreate is not
required to lose it. That costs nothing here, because every secret written to
`/tmp` is read back into the test process in the same breath it is created, and
none is re-read after a restart point.

**A third restart was needed, and finding out why was the substance of this
change.** The client-recovery block already carried a dedicated credential to
isolate its request budget; that isolates the token bucket and not the per-IP
one above it. Together with the section before it, it is ~128 requests against a
120/min ceiling. It had been fitting only by accident: the suite ran slowly
enough that the limiter's 60-second window rolled over mid-phase and handed it a
second budget. At full speed all 128 land in one window, and `recover-client` —
which does not retry — failed with `client or server is busy`. The restart makes
the isolation that comment intends actually reach the bucket that binds.

The four hand-copied health-poll loops became one `wait_healthy`, which also
catches the `ValueError` a 502 from Caddy produces when its non-JSON body
reaches `json.load` — the one case the copies did not handle, and the one a
compose restart creates.

Measured end to end, both passing: native 188.0 s to 5.3 s, compose 192.0 s to
9.8 s. The limiter's own behavior is unaffected and stays covered by
`rate_limit_bounds_authenticated_requests` in `server/notes-server/tests/http.rs`.

## 1.1.8 - correct the crate layout in the agent instructions

The `Layout:` line in `CLAUDE.md` and `AGENTS.md` listed `packages/ui/` as part
of the tree. That directory does not exist and never has: ADR-043 defers it
until real sharing requires it, and `docs/ARCHITECTURE.md` annotates it as "may
stay empty until 0.4 needs it". Only the two agent files presented it as a
current fact, which is the shape of stale documentation that does damage — an
instruction file carries the authority of being the first thing read.

Checking the rest of the line before editing turned up a second error in it. The
crate list named six of the eight crates under `crates/`, omitting
`notes-markdown` and `notes-model` — the Markdown parse/render/sanitize layer
and the foundation crate that every other one depends on for ids, paths, stat,
caps and errors. Both are now listed, in the same alphabetical order.

`docs/ARCHITECTURE.md` keeps its `packages/ui/` row on purpose: it is annotated
as deferred and is the record ADR-043 points at, so removing it there would
erase a decision rather than correct a fact. The twins remain byte-identical
below the H1.

## 1.1.7 - update trash to 5.2.8

The desktop trash integration moves from 5.2.7 to 5.2.8. Its Windows backend
now resolves through the current `windows` 0.62 family instead of the older
0.56 family; Linux and macOS behavior keep the same public interface. The
dependency branch passed the complete GitHub matrix before versioning, and the
versioned lockfile was regenerated from the current 1.1.6 master rather than
copying a stale pre-uuid resolution.

## 1.1.6 - update uuid to 1.26.1

The lockfile moves `uuid` from 1.26.0 to 1.26.1. The patch release fixes an
overflow panic when converting timestamps to `SystemTime` and corrects the v7
counter placement without changing this repository's declared dependency
surface. The complete GitHub matrix passed on the dependency branch after it
was refreshed onto 1.1.5; the versioned delivery was then checked again from
the current master before merge.

## 1.1.5 - enforce the root jail at the open, not only at the path

`LocalFs::resolve` checked every path segment with `symlink_metadata` and then
returned a path the caller handed to `fs::read` or `fs::File::create`, both of
which follow symlinks. The gap between the check and the syscall was the jail's
whole coverage, and this product's premise is that other tools write in that
folder — a sync client, a `git checkout`, a restore from backup.

The temporary file needed no race to exploit. `tmp_path` is deterministic by
design — `.{name}.tmp` beside the note, so a crash leaves at most one to clean
up — which also makes it predictable. A symlink left at that name received the
next save's bytes wherever it pointed, outside the workspace, through a path the
jail had already approved. The new regression test writes through such a link
and asserts the outside file is untouched; run against the previous code it
fails with the outside file overwritten.

Reads now open with `O_NOFOLLOW` on Unix and report `ELOOP` as the same
`SymlinkNotFollowed` the path check produces. The temporary file is unlinked —
which removes a link, never its target — and then created with `O_CREAT|O_EXCL`,
which refuses a symlink outright; losing the race between the two refuses the
write rather than redirecting it. A divergence check that meets a symlink
reports `Diverged`, so the write is refused instead of followed.

This closes the final component and says so. An intermediate directory swapped
mid-operation is still followed: closing that needs
`openat2(RESOLVE_NO_SYMLINKS)`, Linux 5.6+ with no macOS equivalent, which would
buy one platform rather than the jail. Windows keeps the path half only, because
its nearest flag opens the reparse point rather than refusing it. ADR-075 records
the boundary and `docs/security.md` no longer claims more than the code does.

`libc` becomes a direct Unix-only dependency of `notes-fs` for `O_NOFOLLOW` and
`ELOOP`. It was already in the tree through `tempfile`, `uuid` and `notify`, so
nothing is added to the build; the constants differ per target and spelling them
out by hand is a portability bug waiting for a platform we do not test on.

## 1.1.4 - decide macOS build reuse by source fingerprint instead of mtime

The two release paths answered "is the build on disk still the build for this
source tree?" differently. Linux hashed every input file and compared the
digest; macOS ran `find -newer` against the DMG. Timestamps cannot answer that
question: a file restored with `cp -p`, or from any checkout that preserves
mtimes, is different from the build *and* older than it, so the test passed and
the reuse path skipped straight to publication. The weaker check was on the side
that signs, notarizes and uploads to the download service — a stale binary
republished under a new version number, with a valid Developer ID signature and
a notarization ticket, and nothing in the output to notice it by.

macOS now calls the same `check`, `record` and `fingerprint` operations Linux
does, writing `.build.json` beside the image after stapling. The manual sha256
comparison and the `find -newer` clause are gone; the shared code already
verified the artifact digest and its sidecar. The macOS path also gained the
during-build guard Linux had: if the fingerprint changes between the start of
the build and the recording, the script refuses rather than recording a
manifest that describes sources the image does not contain.

Measured on Linux against the shared implementation: a source file given
different content and a 2020 mtime is invisible to `find -newer` against the
build, and changes the fingerprint. The call shape macOS now uses was exercised
directly — matching state reuses; a changed fingerprint, version or build mode
and a tampered image each refuse with their own reason. The 11 packaging
orchestration tests and the 5 updater publication tests pass.

`tools/linux-build-cache.py` is now `tools/build-cache.py`. It was named for its
only caller, and it has two.

**Not verified on macOS.** The Darwin branch of `build-local.sh` cannot execute
on a Linux host; the Python it now calls is covered above, the shell around it
is not. The next macOS build establishes the first manifest and costs one
rebuild.

## 1.1.3 - ignore the CPython bytecode the gate generates

`tools/check.sh` runs the Python packaging and updater suites, which import
their module under test, so CPython writes `tools/__pycache__/` on every run of
the gate. Nothing ignored it, so a clean checkout reported an untracked
directory it had created itself.

In a repository whose first rule is that everything is versioned and the only
exception is a secret, an untracked directory appearing on its own is not
harmless noise: it is one `git add -A` away from putting compiled bytecode in
the history, where it would go stale against the source it was built from. It is
derived, reproducible build output of the same class as `target/` and
`node_modules/`, and it is ignored under the same ADR-011 those entries cite.

## 1.1.2 - degrade the Windows cross-check when its C compiler is missing

The `clippy (windows)` step guarded itself on `rustup` and on the
`x86_64-pc-windows-gnu` target, but never on the MinGW C compiler that bundled
SQLite needs to build for that target. On a machine with the target installed
and no compiler — a Debian workstation without `gcc-mingw-w64-x86-64` — the
guard passed, `cargo` reached `libsqlite3-sys`, and cc-rs failed the whole gate
with sixty lines of environment probing that never name the missing package.

That contradicted the step's own stated design: a missing prerequisite degrades
to a printed warning, because refusing to run the remaining eighteen checks over
a cross-check helps nobody. The gate was red on the owner's Linux machine for a
reason that was not the code, and a permanently red gate is an ignored gate.

The guard now checks `x86_64-w64-mingw32-gcc` before installing the target, and
reports the package to install in one sentence. Measured on that machine: the
step prints `WARNING, not run — no MinGW C compiler (gcc-mingw-w64-x86-64 on
Debian, mingw-w64 on Homebrew)` and the gate continues. `NOTES_NO_WINDOWS_CHECK`
and the install-the-target behavior are unchanged; D-01 in
`docs/DECISIONS-0.1b.md`, which described the old two-prerequisite degrade, was
corrected in the same pass.

## 1.1.1 - remove the Rust 1.96 Clippy blocker from the release gate

Rust 1.96 started flagging an unnecessary borrow in a sync-client regression
test, making every dependency pull request fail Clippy on Linux, macOS and
Windows even though the same failure was already present on `master`. Pass the
owned path directly to `WorkspaceService::with_data_dir`; runtime behavior and
the test's workspace isolation remain unchanged.

Native `cargo clippy --all-targets -- -D warnings` passes after the change. The
separate macOS watcher timing failures remain in the queue and are not described
as fixed by this release.

## 1.1.0 - add guarded desktop update installation

Check for desktop updates after startup and every six hours, with manual checks,
version dismissal and explicit installation/restart after the workspace closes.
Hold the input barrier during installation and verify workspace state natively;
failures remain retryable. Arch packages stay managed by pacman. Frontend tests,
application Clippy and native builds passed; installed upgrade acceptance and
existing unrelated full-gate failures remain documented in the queue.

## 1.1.0 - publish reusable signed updater payloads

Pin a dedicated Tura signing key and publish separate HTTPS feeds for macOS,
AppImage, deb and rpm. Persist signed payloads before publication so retries
reuse completed builds. Extend ADR-072 with authenticated update distribution.
Native macOS and Linux ARM64 packages, pinned signatures, tamper rejection and
build reuse were verified. Live publication awaits the correct application
path on the private host.

## 1.0.5 - reuse completed Linux builds when retrying publication

Record completed bundles before any upload and reuse them when version, native
host, source content and artifact checksums still match. A failed SCP or ingest
can now be retried with --publish without npm ci or compilation. Only missing or
invalid requested formats are rebuilt; --force explicitly rebuilds. Tests cover
failed uploads followed by a successful publish without build tools, source
changes and deletions, missing/corrupt artifacts and version changes.

## 1.0.4 - publish desktop installers through the private host

Use b3sys@100.64.100.242 as the default SCP/SSH destination on Linux and macOS.
The public domain remains the download-page URL. Explicit destination overrides
remain available; the runbook explains how to update old saved overrides.

## 1.0.3 - support local Linux installer builds

Route Linux builds through a native packaging pipeline instead of rejecting the
platform. Build deb and AppImage packages by default, allow explicit rpm
selection, check dependencies before compilation, restore the version placeholder
on errors and select only fresh artifacts from an architecture-specific output
directory. Add deploy.sh as an alias with explicit publication, verified upload
checksums and the existing download-service ingestion contract. Preserve the
macOS signing pipeline. Regression tests cover dispatch, cleanup, missing output,
invalid options, missing libraries and failed upload verification. Debian 12
ARM64 builds produced deb, AppImage and rpm packages with verified checksums.
The full gate still reports the existing sync-client Clippy and deep-index test
failures, documented in the runbook and queue.

## 1.0.2 - ask pacman which desktop entry the package installed

1.0.1 fixed the PKGBUILD and the Arch job got further: the package builds and
installs. It then failed on the check 1.0.1 rewrote alongside it, and that check
was wrong in a way worth naming. Asserting `notes.desktop` broke on the rename,
so it became a glob over `/usr/share/applications` — but the build container
already carries entries from gtk3 and its dependencies, and `find -print -quit`
returned one of those. The `Exec=` assertion then failed against somebody else's
file, on a package that was correct.

The entry now comes from `pacman -Ql notes-bin`, which is the one source that
knows what this package installed, parsed with `sed` rather than `awk '{print
$2}'` because the path contains a space — and a filename this repository has
just decided not to predict is exactly the kind it must not split on. The icon
is checked the same way, against the package's own file list.

## 1.0.1 - install the desktop entry the bundler produced

The Arch job failed on 1.0.0 and that release shipped with no Arch package. The
Tauri bundler names the Linux desktop entry after `productName`, so renaming the
application to Tura Notes turned `notes.desktop` into `Tura Notes.desktop`,
and both the PKGBUILD's `install` line and the job's post-install check had the
old name written out by hand. The package step now takes whatever
`share/applications/*.desktop` the tarball carries, under the same basename, and
fails loudly when there is none; the check asserts that an entry landed and that
its `Exec=` launches the binary the package installs, which is the property that
has to hold. Arch and Debian now install the same desktop file ID because both
come from the bundler, and the next rename cannot break one platform only.
Recorded as ADR-071.

## 1.0.1 - sign and notarise the macOS build from the local pipeline

`build-local.sh` is now the macOS release pipeline rather than a local
verification build. It reads the Developer ID certificate and the notarisation
credential from the keychain of the machine that builds — which is where a
signing key belongs, and the reason the `build.yml` macOS job has never run —
signs and notarises the app, staples the ticket into the DMG and records a
sha256 beside it. `--publish` uploads the result to samirhv.com.br through one
scp and one `php artisan files:add`, then reads the hash back from the server,
because a truncated upload leaves a file that exists and fails only in the
user's browser. Publishing refuses an unsigned or unstapled image, so ADR-024 is
enforced by the tool instead of remembered.

The sha256 is written after stapling. Stapling rewrites the image, so the hash
taken before it described a file that no longer existed — the symptom was a
build that could never be reused, and the consequence would have been a
published number that no download ever matched.

Carried over from the rest of the fleet: a per-step clock, a toolchain preflight
that fails in under a second with an actionable message, `git pull --ff-only`
before packaging, ejection of DMG images a killed build left mounted, and reuse
of an on-disk build whose sha256 still matches and whose sources are no newer.
INT and TERM restore the stamped configuration placeholder as EXIT already did,
so an interrupted notarisation no longer breaks the next commit. Recorded as
ADR-070.

## 1.0.0 - introduce the Tura Notes identity

Adopt Tura Notes with an editable ribbon-T logo, platform icons and a branded
welcome screen. Rename the repository to tura-notes and update canonical links.
Keep the existing application identifier, executable and data paths so installed
users retain their notes and settings. The owner-selected 1.0.0 release does not
close the remaining device acceptance and sync work tracked in the queue.
Local installer output now selects the artifact for the version just built.
The macOS DMG and frontend checks pass; the full gate retains the unchanged
sync-client Clippy and watcher timing failures documented in docs/brand.md.

## 0.20.27 - import PDF text as Markdown

Add a desktop PDF import flow that extracts plain text into an editable preview.
The original PDF and its images remain outside the workspace; only an explicit
save writes a new Markdown note. The backend bounds input size and the UI test
covers reviewing text before the save callback runs.

## 0.20.26 - add the local macOS installer build

Add a root `build-local.sh` that produces a local macOS DMG for installed-build
verification. It checks the host toolchain, synchronizes the checkout by
default, stamps the package version temporarily, restores the committed
configuration placeholder, and never publishes an unsigned artifact. Document
the output path and local-only boundary in the runbook.

## 0.20.25 - cover receiver capture under an open application

Exercise receiver capture through the desktop controller while the same
application data has an open workspace. The controller refuses without a
publication, then preserves a note identity through two closed rename passes.
A later missing file leaves the outbox unchanged rather than inferring a
tombstone. Update the sync record and queue with this deliberate boundary.

## 0.20.24 - verify restored identities across two devices

Extend the native TCP and Compose HTTPS acceptance smoke with a restored
receiver application-data directory. The real receive client explicitly
reconciles its unchanged source identity, then completes guarded move and
delete effects using the restored registry. Refresh the queue and roadmap so
only receiver edge cases and owner acceptance remain in sync 0.6.

## 0.20.23 - reconcile restored application identities

Add an explicit local receive-queue operation for application data restored
independently from its fully applied queue. It re-observes unchanged live files,
checks them against immutable remote content hashes, and updates only their
operational local identities. Regression tests cover a later guarded update
through the restored registry and refusal without checkpoint or source writes
when a file changed.

## 0.20.22 - compact acknowledged linear sync payloads

Extend the offline sync retention pass beyond resolved divergent branches to
strictly linear, unanimously acknowledged non-head publications. Keep immutable
revision metadata and append-log cursor positions, retain the current live
payload as a receive baseline, and require the client to fetch the exact compact
server envelope before replacing local bytes. Focused server, transfer and new
receiver tests cover baseline application and causal replay.

## 0.20.21 - keep implementation records out of the queue

Move the durable product specification and superseded planning drafts from
`.continue/` into `docs/`, reduce the interface, index and sync queue files to
their actual unfinished work, and make the documentation index point to the
delivered records. The queue now lists only implementation, physical-device and
owner-acceptance work that remains open.

## 0.20.20 - recover scoped receiver queues

Allow `recover-client` to audit and extend a restored scoped queue across
invisible server cursor positions. Compare only the credential-visible ordered
publications while preserving the absolute cursor, pending local branches,
application receipts and source files. Continue to refuse pending pairing and
mixed application backups. All 57 client integration tests and 17 library tests
passed, including recovery across interleaved out-of-scope publications.
The full local gate retained its existing watcher startup timing failure; every
remaining gate stage passed.

## 0.20.20 - retire revoked sync devices explicitly

Add offline operator commands to list sync devices and permanently retire one
device after its owning credential is revoked. Remove only that device's
application receipts, retain every revision and other device receipt, and keep
the operation under the server instance lock with an audit event. All 28 server
integration tests passed; native Clippy passed for the server and sync client.

## 0.20.19 - compact acknowledged receiver branches

Compact a receiver's retained divergent branch payloads only after its local
application receipts were acknowledged and the server returns the exact
metadata-only envelope. Preserve causal revisions, source files, application
state and subsequent synchronization. Keep unresolved or server-unconfirmed
bytes exportable and process at most 20 resolutions per explicit invocation.
All 56 client integration tests and 17 library tests passed, with continued
application after compaction. Two existing receiver guard tests refused once
during broader runs and passed in the complete client run and isolated reruns.

## 0.20.19 - prune resolved server payloads

Add an offline operator prune for divergent branch payloads whose resolution or
descendant was acknowledged by every known device. Retain revision metadata,
tombstones, heads and append cursors, preserve pre-prune retry idempotency, and
refuse remotely supplied metadata-only history. Verify stopped-server locking,
scope authorization, atomic persistence and backup restoration.
All 27 server tests and the sync-domain suite passed, as did native/Windows
clippy, TCP smoke, generated contracts, byte preservation and frontend checks.
The full local gate retained its existing watcher timing failure; a separate
index timing test failed only under concurrent load and passed isolated.

## 0.20.18 - verify interrupted two-device effects

Reconstruct receipt loss after receiver moves and deletions with separate CLI
processes over TCP and HTTPS. Verify unchanged moved-file bytes and timestamps,
retry acknowledgments, and retain files recreated before a replay. Exercise
restored uploader recovery against the same real server. Keep physical mobile
lifecycle and installed-release acceptance in the queue.

## 0.20.18 - recover restored client transfer queues

Audit an older unscoped client cache against the complete server prefix before
recovering another page. Clear only identical published outbox entries, preserve
unpublished branches and application receipts, and checkpoint successful batches
atomically. Refuse corrupt, divergent, scoped and mixed backup states without
source writes. Cover bounded recovery, transport interruption and retained local
conflicts with integration tests. All 55 client integration tests and 17 library
tests passed, as did native/Windows clippy, generated bindings, frontend checks
and the remaining workspace suite. The full local gate retains the existing
watcher startup timing failure.

## 0.20.17 - expose receiver file capture options

Expose independent default-off desktop options and CLI commands for capturing
new receiver notes and recognized local renames. Keep source application
explicit. Scoped TCP smoke verified both changes on another receiver; 82
frontend tests, native/Windows clippy, generated bindings and the remaining
workspace suite passed. The full local gate failed only the existing watcher
startup timing test; its assertion remains unchanged.

## 0.20.17 - retain receiver file changes

Retain local-only receiver notes as durable causal roots and recognized moves
as revisions of the same remote identity. Guard captures with an exclusive,
draft-free workspace and confirm observed bytes without rewriting source files.
Preserve successive edits and moves across transfer interruptions and reject
occupied destinations. All 48 client integration tests and 17 library tests
passed, including empty binding, root divergence and pending path collisions.

## 0.20.16 - schedule saved receiver edits explicitly

Add a separate opt-in for capturing already synchronized same-path receiver
edits during desktop transfer passes. Keep source application explicit. Validate
the setting and repeat captures with controller and UI tests, plus scoped TCP
round trips. All 40 client integration tests, 17 library tests, 81 frontend
tests, native/Windows clippy and binding verification passed. The existing
watcher startup timing gate failed locally; the remaining workspace suite passed.
One capture guard refusal did not recur in four diagnostic runs or the final run.

## 0.20.16 - queue saved receiver edits without a remote conflict

Retain ordinary saved receiver edits as immutable causal publications. Confirm
published captures from guarded source observations without rewriting files,
while preserving subsequent edits and explicit divergent resolution.

## 0.20.15 - verify device recovery after server rollback

Exercise two-device recovery, interrupted replay, retained local edits and
application receipts after restoring an older server history. Native TCP backup
restore, 34 client regressions, native/Windows clippy and the remaining workspace
suite passed. The existing macOS watcher startup timing test failed locally;
its threshold was not changed. The receive-interface regression now waits for
enrollment to finish before clicking Apply; all 80 frontend tests passed.

## 0.20.15 - recover retained publications after server rollback

Add explicit CLI recovery that verifies an exact unscoped server prefix before
replaying retained immutable publications with their original identifiers and
normal authorization. Preserve client cursors, pending work and source files.

## 0.20.14 - expose desktop synchronization controls

Add typed native commands and an accessible localized sync panel for enrollment,
reconciliation confirmation, schedules, received application, retained history,
conflict capture/recapture, explicit resolution and original-byte export. Preserve
the editor barrier and require closed workspaces for filesystem effects.
Validated native reconnection, conservative pause, automatic upload and history
against a disposable loopback server. Native/Windows clippy, frontend and TCP
checks passed. The existing macOS watcher timing test failed locally; the
remaining workspace suite and new client regressions passed separately.

## 0.20.14 - schedule bounded background device transfers

Add an opt-in desktop worker with persisted connection settings, network/power
pauses, bounded batches and retry backoff. Keep source application explicit.

## 0.20.13 - apply recoverable device bundles

Capture explicit current-head tombstones and order rename cycles without source
writes. Transfer referenced attachments, retain divergent binary bytes, guard
local replacements and resume individual file intents before note acknowledgment.
Expose bundle application and private attachment export through the CLI. Update
the queue and document recovery boundaries. Native/Windows clippy, all new
regressions, real TCP transport, byte-preservation and frontend checks passed.
The existing macOS watcher startup timing test exceeded 100 ms locally, including
an isolated repeat; the rest of the workspace suite passed separately.

## 0.20.13 - guard sync filesystem effects in core

Correlate closed rename permutations using unique native identities plus unchanged
bytes. Capture referenced binary files through the workspace jail and restore
attachments under exclusive workspace ownership with BaseRev preconditions.

## 0.20.13 - validate referenced attachment publications

Extend immutable publications and retained branches with bounded attachment
manifests. Validate Markdown references, exact hashes, decoded quotas and every
historical scope. Translate subfolder attachment paths at the transport boundary
and document the optional wire fields in OpenAPI.

## 0.20.12 - exercise the expanded device workflows over real transport

Add TCP/HTTPS CLI scenarios for receiver source effects and scoped enrollment,
including original-byte retention, identity confirmation and accurate receipts.
Document recovery boundaries and update the implementation queue. Native/Windows
clippy, new-flow tests, TCP smoke and frontend checks passed. The existing macOS
watcher startup timing test exceeded its 100 ms local budget in the full suite;
its isolated repeat passed, and the remaining workspace suite passed separately.

## 0.20.12 - confirm scoped pairing against observed folder contents

Pin the selected credential namespace and translate all publication paths while
preserving filtered server cursor positions. Preview reconciliation against local
identities and bytes, then confirm its digest after checking for unseen remote
entries. Equal files link, local-only files stage uploads, and remote-only files
wait for application. Divergent bytes refuse confirmation without source changes.

## 0.20.12 - apply receiver move and deletion resolutions recoverably

Apply explicit receiver path/tombstone choices under the captured source guard,
with durable intent before filesystem effects and retained original history.

## 0.20.11 - expose explicit receiver recapture in the CLI

Add recapture-conflict with the pinned application data directory. Document
publication-before-recapture for a prepared choice, retained ancestry, source
preconditions and capacity limits. Real TCP smoke exercises recapture before
resolution; recovery tests cover repeated capture, published choices, lost
responses, refusal boundaries and branch capacity. The full local gate passed,
including native/Windows clippy, workspace tests and frontend checks.

## 0.20.11 - recapture receiver edits without losing retained branches

Extend an unresolved receiver capture with newly saved bytes while preserving
prior branches and the actual application receipt. Require another explicit
resolution before publication/application, retaining existing source guards.

## 0.20.10 - document explicit receiver restoration after remote deletion

Document the explicit resolve-to workflow for remote rename/delete conflicts,
its applied-path constraint and the remaining local source effects. Extend real
CLI smoke through publication, restoration and acknowledgment for both cases.
The full local gate passed, including workspace tests, native/Windows clippy,
TCP integration, byte preservation, fixtures and frontend checks.

## 0.20.10 - restore receiver conflicts at their applied path

Allow explicit live restoration at the receiver's applied path when the remote
history renamed or deleted the note. Retain both branches and supersede remote
ancestor revisions without applying their source effects or sending false
receipts. Implicit path choices and local move/delete effects remain refused.

## 0.20.9 - expose the receiver conflict recovery workflow

Add capture-conflict and apply-resolution commands for saved same-path receiver
edits. Document explicit resolution, durable application progress, compatibility
and the remaining source rename/delete and recapture boundaries. Real CLI smoke
verifies publication, repeat application and accurate acknowledgments. The full
local gate passed, including native/Windows clippy, workspace tests, TCP smoke,
byte preservation, fixtures and frontend checks.

## 0.20.9 - resolve saved receiver edits without false application receipts

Capture a receiver's saved local edit against its application identity under an
exclusive closed-workspace session. Retain exact bytes and their observed source
revision as a conflict branch, without overwriting the note or advancing an
application receipt. Reuse explicit two-parent resolution for the captured edit. Apply only its
published result under the captured source revision guard; defer unrelated notes
and skip superseded revisions without sending false application receipts.
Regression tests cover lost responses, crash recovery, interleaved notes, drafts,
open workspaces and additional local edits.

## 0.20.8 - document explicit path and tombstone resolutions

Document resolve-to and resolve-delete, their source-file boundary and the
remaining receiver work. Record permission, collision, lost-receipt and source
preservation regressions plus real CLI smoke coverage. The full local gate
passed, including native/Windows clippy, workspace tests, TCP smoke and frontend
checks. The expanded smoke respects the production credential rate window;
client busy errors now also describe server backpressure accurately.

## 0.20.8 - resolve renamed and deleted upload branches explicitly

Allow an explicit result path and either chosen file bytes or a tombstone when
resolving divergent upload heads. Preserve the legacy same-path command's
refusals and the existing two-parent, capacity and expected-head guards. These
choices stage history without moving or deleting source files.

## 0.20.7 - expose explicit conflict resolution in the device CLI

Add independent fetch, conflict inspection, branch export and file-based resolve
commands so a blocked upload queue can retain both histories and resume after an
explicit choice. End-to-end CLI smoke verifies publication and guarded receiver
application without replacing uploader source files. Regression tests cover a
second remote race, lost response, restart and export of retained original bytes.
Update the protocol contract and remaining queue. The full local gate passed;
installed-release owner acceptance remains open.

## 0.20.7 - preserve divergent history in explicit resolutions

Accept bounded branch history atomically with an explicit two-parent resolution.
The observed remote head remains a compare-and-set precondition, every branch
retains its original bytes and permissions, and failed publication changes no
head or source file. The client stages chosen bytes with both observed parents
and durably retains its rejected revisions inside the new envelope. Existing
linear publications retain their wire format.

## 0.20.6 - connect received queues to exclusive editor sessions

Add app controls to open a prepared receive queue and apply bounded batches.
Freeze editing and reject concurrent IPC until verified clean reloads are
installed; retain the barrier after uncertain outcomes or incomplete recovery.
Dirty buffers, drafts and active composition refuse admission. Update the sync
contract and queue to put divergence handling next. The full local gate passed,
including Windows cross-target clippy, client recovery and frontend barrier
regressions. The development app launched, but native UI automation could not
access its unbundled window; installed-release owner acceptance remains open.

## 0.20.6 - adapt received queues to open sync sessions

Reuse the receive queue's durable intent and receipts through an exclusively
owned open core session. Advance clean buffer revisions within a batch and
return verified reloads after success or partial failure, preserving earlier
receipts when a later revision refuses application. Regression tests cover
multiple updates to one open note and dirty-buffer refusal.

## 0.20.5 - document exclusive sync host responsibilities

Document exclusive admission before buffers open, complete buffer snapshots,
input freezing, clean reload and separate durable receipt persistence. Record
ADR-049 and keep the frontend barrier, queue adapter and app controls in the
implementation queue. The full local gate passed with Rust tests serialized;
focused application tests and native/Windows clippy passed after the final
state-location guard. No installed-app interaction is claimed.

## 0.20.5 - guard received writes in an exclusively owned open workspace

Add opt-in exclusive core sessions for a future editor sync host. Reuse the
existing guarded application path without closing the workspace, and require
observed buffer snapshots before writing: changed buffers, stale clean buffers,
suspended notes and drafts are refused before durable intent. Keep the ordinary
shared-session CLI boundary intact. Refresh clean note reads and invalidate the
path index after application; app controls and the frontend editing barrier
remain queued.

## 0.20.4 - declare the CSS side-effect import for TypeScript 7

`typescript` 5.9 to 7.0. The native compiler found exactly one thing in this
codebase, and it was right: `import "./styles.css"` in `main.tsx` is a
side-effect import of a module with no declaration anywhere, which 5.x accepted
silently and 7 reports as TS2882.

The fix is the file this project never had. Vite ships the declarations for the
assets it resolves, and `src/vite-env.d.ts` is the reference to them — the same
shape as the existing `src/vitest-dom.d.ts`, which points at the DOM matchers
for the same reason. It is a gap being closed rather than a workaround: the
import was always untyped, and only the compiler changed its mind about saying
so.

`tsc --noEmit`, 72 frontend tests and the production build all pass, and with
this the whole of `tools/check.sh` is green across all thirteen dependency
updates of 0.20.4.

## 0.20.4 - move the frontend to React 19 and Vite 8

`react` and `react-dom` 18 to 19 with their `@types`, `@vitejs/plugin-react` 4
to 6, `vite` 6 to 8. The two React packages are one subject and not two, because
a tree holding `react` 19 against `react-dom` 18 is broken in a way no
typecheck reports. Nothing in `src/` needed a change: the app renders through
`createRoot` already and uses no API that 19 removed.

Vite 8 bundles with rolldown and minifies with oxc, and no longer ships esbuild
at all — so `minify: "esbuild"` in the config became a request for a package
that is not installed. It failed in `renderChunk`, *after* 2 034 modules
transformed successfully, which reads like a plugin bug rather than a
configuration one; the comment now in `vite.config.ts` is there to save the next
reader that ten minutes. `build.target` still decides the syntax floor, checked
rather than assumed: building the same tree at `es2015` and at
`es2021/chrome100/safari15` produces different bytes, so the WebView floor this
app ships against is still being applied.

72 frontend tests and the whole of `tools/check.sh` pass.

## 0.20.4 - convert index sizes at the SQL boundary for rusqlite 0.40

`rusqlite` 0.37 to 0.40 and `libsqlite3-sys` 0.35 to 0.38. The major removes the
`ToSql` and `FromSql` impls for `u64`, which is the honest thing to do — a SQLite
INTEGER is an i64, and the old impls hid a conversion that could fail at runtime
on a value no file size will ever reach. Three statements and one row read in
`notes-index` were relying on them.

The conversion now happens explicitly at the four sites that touch SQL, and
`Seen::size` and `Cached::size` stay `u64` for every caller: this is a boundary
detail, not a change to the crate's surface. The stored representation is
identical, so the schema version stays 2 and **no reindex is forced** — an
existing index opens and answers as before.

## 0.20.4 - carry base64, dirs and ts-rs to their current majors

`base64` 0.22 to 0.23 in the three crates that encode credentials and payloads,
`dirs` 6 to 7, and `ts-rs` 10 to 12. No call site changed: the APIs this
repository actually uses are the same across all three majors.

`ts-rs` is the one that could have been expensive, because it writes the
TypeScript the frontend compiles against and a changed emitter is a changed wire
contract. Regenerating under 12 produces all 72 files byte-identical, so the
generated-types gate stays a no-op and the frontend needed nothing.

## 0.20.4 - carry the CI actions to their current majors

`actions/setup-node` 4 to 7, `actions/setup-python` 5 to 7,
`actions/upload-artifact` 4 to 7 and `actions/download-artifact` 8. Every call
site passes only inputs that survived the majors — `node-version`, `cache`,
`cache-dependency-path`, `python-version`, `name`, `path`, `retention-days` —
so the bump is the version and nothing else.

The upload/download pair is the one worth checking rather than assuming:
`build.yml` uploads `linux-tarball` in one job and reads it back in another, and
an artifact written by one generation is not readable by the other. Both ends
stay on the post-v4 generation, so the handoff is unchanged.

## 0.20.3 - acknowledge durable device application receipts

Add explicit, resumable device acknowledgments derived only from durable local
application receipts. The server binds each device to its first credential,
checks historical scope and causal progress, and persists receipts separately
from storage acceptance. Lost responses can be retried without writing source
notes or claiming that cached content was applied. Active-editor integration
remains queued. Regression tests exercise lost responses, restart, bounded
batches, legacy checkpoints, unapplied content, credential ownership, causal
progress, scope, revocation and backup/restore; the real TCP smoke exercises
the new CLI command.

## 0.20.2 - preserve disk-full classification through contextual IO errors

Classify StorageFull and QuotaExceeded even when a library adds path context
and removes the raw OS error code. The Linux ENOSPC gate caught this when
atomic note creation used tempfile: the write failed safely but was reported
as generic IO. Cover both contextual error kinds and retain the real full-disk
regression, with a diagnostic that prints any unexpected result.

## 0.20.1 - resume guarded application from durable client checkpoints

Add an explicit receive-only apply command with a pinned app data directory,
per-revision local receipts and recoverable write intent. Refuse local edits,
preexisting destinations, incompatible state and unsupported renames/deletions
without discarding received bytes. Exercise real transfer/application and local
conflict refusal, plus a lost application receipt without a second source write.
Document the closed-workspace boundary and keep active-editor integration and
server device acknowledgments in the queue. The full local gate passed with
Rust tests serialized after the unchanged watcher timing test exceeded its
100 ms limit under parallel macOS load; native and Windows clippy also passed.

## 0.20.1 - apply received content through guarded core writes

Apply received creations and same-path updates only while the workspace is
closed in cooperating core processes. Preserve drafts and reject stale local
revisions, destination collisions and unsupported operations. Persist intent
before source writes so interrupted application can resume without rewriting
newer local content. Keep application receipts distinct from transfer receipts.

## 0.20.0 - refresh the remaining milestone queue

Record the shipped domain, server inbox and device transfer client separately
from guarded source application, conflict handling, broader pairing, deletions,
attachments, scheduling, UI and retention. Keep mobile implementation and owner
installed-release acceptance visible, with remote MCP following sync. Correct
the scope index to reflect partial implementation without removing open work.

## 0.20.0 - ship the verified device transfer client

Package the standalone client and exercise two real processes through the native
server and the CI HTTPS proxy. Verify offline restart, untrusted certificate
refusal, explicit test-CA trust and exact received-byte export while preserving
source folders. Include the client in cross-target checks and build transport
binaries explicitly before smoke tests.

## 0.20.0 - resume device revision transfers from durable queues

Add an explicit sync client that captures saved source bytes through core,
queues immutable publications offline and retries unchanged UUIDs after restart.
Pin the selected server and workspace, verify bounded responses and persist
received content before advancing its cursor. Keep conflicts and failures in
the local queue, never acknowledge source application or modify dirty notes.
Document the remaining sync, mobile, MCP and installed-release acceptance queue.

## 0.19.1 - expose immutable revision transfer over authenticated HTTP

Expose incremental metadata pages, original revision fetches and idempotent
conditional publication through the existing HTTPS and bearer boundary. Reuse
workspace permissions, protect entire historical paths and report storage
separately from source application. HTTP and TCP tests cover retries, stale
writes, concurrency, quota refusal, review scope and backup recovery. The device
outbox, workspace application and sync UI remain open.

## 0.19.1 - persist scoped sync revision inboxes

Persist original revision bytes and causal heads in one bounded, atomic server
transaction, so a stored revision cannot refer to missing content. Validate
history and hashes on reopen, retain tombstones until explicit capacity refusal,
and include inbox data in offline backups while excluding its process lock.
Future or corrupt state is refused without replacement.

## 0.19.0 - preview pairing through core inventories

Expose a standalone notes-sync-plan command over bounded core inventories of
two mounted folders. Distinguish upload, download and reconciliation; preserve
raw bytes, existing identities and note visits while reporting links, unique
notes and conflicts. Reject state directories inside source folders before
creating anything. Package the preview separately and keep the unfinished
transport, outbox, content application and UI explicitly in the sync queue.

## 0.19.0 - model causal revisions for synchronization

Start milestone 0.6 with a separate notes-sync domain crate. Track immutable
revisions, parentage, renames, tombstones and device acknowledgments without
using modification time to elect a winner. Produce deterministic incremental
plans that preserve conflicting edits and refuse path collisions, stale
resolutions and unrelated histories. Persist schema-versioned metadata through
locked, atomic compare-and-set transactions that preserve invalid/future state.

## 0.18.1 - exclude process locks from portable server backups

Windows enforces locked byte ranges even when the lock file contains no data,
so archiving a live backup guard failed before the archive could be published.
Keep the guards held and omit only regenerable operational lock files; source
files, credentials, identities and SQLite state remain in the backup. Exercise
the documented offline container backup/restore path as well as HTTPS, using
an isolated one-off container without a network or competing static address.

## 0.18.0 - package the self-hosted server with HTTPS operations

Provide a non-root container, a Compose deployment behind Caddy HTTPS, a
versioned OpenAPI contract and operator backup/restore instructions. Add real
TCP and container TLS acceptance alongside the existing workspace gate. The
server remains opt-in; desktop sync and remote MCP remain later milestones.

## 0.18.0 - serve scoped notes through a conditional REST API

Add the independent notes-server executable for one owner and per-integration
credentials. Reuse core permissions, root confinement, identity locks and
durable append receipts for path-addressed CRUD and search. Enforce bounded
bodies, pagination, request rates and concurrency; preserve source formatting
and reject stale complete revisions. Persist revocable credential digests and
bounded authorship events without tokens, note paths or content. Offline
backups include source bytes and operational state, refuse a live server and
restore only into a new directory. Future state schemas are refused unchanged.

## 0.17.0 - prepare the filesystem core for mobile targets

Merge the reviewed mobile foundation after the completed local knowledge work.
Make the trash dependency and capability desktop-only while preserving the
0.3 guarded-write changes. Reconcile the PR's obsolete version and ADR numbers,
state that generated mobile projects and layouts are still pending, and add
an iOS simulator core check to CI. This integrates the foundation of milestone
0.4; it does not claim a usable mobile application or device acceptance.

## 0.16.1 - preserve indented separators in YAML properties

Only an unindented Markdown metadata fence ends front matter. An indented
`---` or `...` inside a YAML block scalar is content; trimming its indentation
silently truncated properties and could hide tags after the scalar. Keep the
original source unchanged and cover both separators and trailing tags in a
regression test. Properties update immediately; upgrading from 0.16.0 requires
Rebuild index for affected cached tags. Publish refreshed packages for this
milestone correction.

## 0.16.0 - expose knowledge navigation and package local MCP

Add Properties, Tags and Backlinks panels, wiki destination selection, an
accessible graph with usable node targets, and safe asynchronous clipboard
image insertion. Publish the standalone Linux MCP archive alongside app
packages. The complete local gate, six real MCP process tests and 72 frontend
tests pass; native debug interaction verified metadata, ambiguity, graph
navigation and backlinks. Installed Linux owner acceptance and its repeat
remain explicitly pending. Keep the independently developed mobile PR intact.

## 0.16.0 - build local knowledge and scoped agent operations

Implement the milestone 0.3 core: read-only YAML and tags, wiki resolution,
backlinks/graph data, reviewed wiki renames, validated clipboard imports and
standalone scoped stdio MCP. Rebuild derived schema 1 documents for the new
parser while retaining operational identity. Cross-process tests found and
now prevent overwrites hidden by equal size/mtime; shared enrollment and
identity locking plus durable append receipts cover concurrent starts and
retries. Version 0.15.0 remains reserved by the independent mobile PR; its merge
must reconcile version and ADR numbering. Owner acceptance remains pending.

## 0.14.1 - isolate empty-file content correlation from inode reuse

Arch CI exposed a fixture that deleted the original empty file before creating
its replacement. A reused inode legitimately entered the native-identity rule,
so the test did not isolate the content-correlation behavior named in its title.
Create both files before removing the original, and additionally assert that
opening the replacement gives it a distinct NoteId. Product behavior is unchanged.
The complete local gate is rerun; installed packages remain the 0.14.0 delivery.

## 0.14.0 - complete the desktop navigation workflow

Expose Files/Recent/Outline, named Words/Literal/Regex modes, index progress,
cancellation/rebuild, and reference review before rename/move. The review lets
users select affected files and cancel without writes; an unavailable index
requires an explicit choice to move without updating links.

Finish the 0.1d implementation pass: mount the Welcome creation dialog, trap
and restore Settings/palette focus, refresh Quick Open while its cache builds,
clean up a divider unmounted mid-drag, cancel late search-start responses, and
prevent reloads from replacing newer typing. English/Portuguese catalogues and
IPC types match. All 69 frontend tests and the full local gate pass. A debug
macOS UI smoke test exercised Outline, Recent and a Words hit at the correct
line. The installed-release owner checks remain unticked in both acceptance
documents; 0.3 is still proposed.

## 0.14.0 - implement the milestone 0.2 core

Add separate operational registry.db and derived index.db, legacy identity
migration with a retained backup, incremental/cancellable FTS5 indexing, recent
history, and guarded incoming/outgoing Markdown reference rewrites. Rewrites
keep original bytes, disclose skipped candidates and report per-file failure.
Registry transactions merge unrelated stale snapshots and refuse conflicts;
newer database schemas are never downgraded. Literal and Regex keep their
existing semantics. Image destinations enter the shared document IR; the golden
fixture changes only metadata, not rendered HTML.

The full local gate passes, including native/Windows clippy, workspace tests,
byte preservation and generated contracts; ENOSPC is Linux-only. The read-only
~/x debug benchmark scanned 6,707 notes: 78.6 seconds initially and 3.7 seconds
with zero unchanged files reprocessed on the second pass. Owner acceptance on
installed Linux packages and the following release remains pending.

## 0.13.5 - preserve focus across menu actions

Choosing a menu item removed the focused button without restoring focus, so
ordinary actions left the keyboard on the document body. Dialogs launched by a
menu also captured a disappearing return target and lost focus on cancellation.
The menu now restores its trigger synchronously before running the action.
An action can then focus its own destination without a delayed restoration
stealing focus back.

Three DOM regression cases cover ordinary selection, launching and cancelling
a dialog, and an action that focuses another control. The first two failed
before the fix. All 14 menu tests and `tools/check.sh` passed, including the
frontend suite and production build; ENOSPC skipped because this machine is
macOS. Manual installed-build acceptance remains pending.

## 0.13.4 - show the repository version in development builds

The macOS About window displayed 0.0.0 during interface acceptance because the
development CLI read the committed packaging placeholder. The npm Tauri entry
now supplies the first version from version.md through an in-memory CLI config
override for desktop and mobile dev commands. Build commands retain ADR-035's
explicit release stamping, and tauri.conf.json stays unchanged.

Five launcher tests cover version extraction, mobile commands, application
argument separation, build passthrough, and refusal of a missing version. They
run in the local gate and frontend CI. The real CLI version/help commands and
`tools/check.sh` passed; ENOSPC skipped on macOS. The existing native window
was not restarted, so visual confirmation of About remains pending.

## 0.13.3 - preserve keyboard intent inside modal dialogs

Pressing Enter on Cancel confirmed a destructive request because the modal's
parent intercepted Enter before the button could activate. Confirmation now
uses each button's native keyboard behavior. Tab and Shift+Tab wrap inside the
modal, and separate input and button refs prevent the confirmation button from
receiving an unsupported `select()` call when it opens. Modal keystrokes no
longer reach background application shortcuts.

Six DOM regression tests cover cancellation, confirmation, focus containment,
text selection, Escape with focus restoration, text submission, and shortcut
isolation. Before the
fix, three failed and confirmation dialogs raised three uncaught exceptions.
A sixth test also reproduced shortcut propagation before its fix. The manual
installed-build acceptance remains pending. `tools/check.sh` passed; its ENOSPC
check skipped because this machine is macOS. The final frontend suite passed
all 55 tests and the production build passed.

## 0.13.2 - disambiguate the dialog component on case-insensitive filesystems

A fresh macOS clone passed all 49 frontend tests but failed the production
build: TypeScript resolved the extensionless `app/Dialog` import against
`app/dialog.ts`, then reported TS2305 and TS1149. The modal component now lives
in `DialogHost.tsx`, separate from the dialog state module even when filename
case is ignored. Its exported component and behavior are unchanged.

The existing TypeScript build is the regression check on macOS; a new unit
test would not exercise filesystem module resolution. `tools/check.sh` passed,
including native and Windows clippy, the Rust suite, byte preservation, and
frontend tests and build. The ENOSPC script skipped on macOS because it needs
Linux. The development app started; interface acceptance remains pending and
this fix does not begin milestone 0.2.

## 0.13.1 - the queue says where 0.1d and 0.2 stand

Two rows in `.continue/README.md`, which is the folder's index and had neither.

`0.1d-interface.md` **stays in the queue** even though the interface is on
screen as of `0.13.0`. Its own header says it leaves when the interface exists
there — but the rule the owner set for this milestone is stricter than the one
the file was written under: a box is ticked after they have walked it on the
installed `.deb` **and repeated it on the release after**. Until then the
milestone is built and unverified, which is a state the queue can hold and a
tick cannot.

`0.2-indice.md` records where the index milestone stopped. The code written for
it — the `notes-index` crate, the SQLite plumbing with WAL and a migration
ladder, five green tests — was **discarded** rather than left on a branch,
because scope §5 says a crate exists only once the milestone that uses it
begins and 0.2 has not begun. What is kept is the part that was expensive: the
crate cut ADR-003 deferred, the argument for `notes-index` touching no
filesystem, and the two-phase `plan`/`apply` protocol that follows from it.

## 0.13.0 - milestone 0.1d ships: the interface, with twenty-six boxes nobody has ticked

The minor the milestone asks for, so `build.yml` produces a `.deb`, an AppImage,
a tarball and the AUR package (ADR-036). `.continue/0.1d-interface.md` §9: the
owner installs it and walks everything at once — the ten areas of this milestone
and the twenty-five flows of 0.1b and 0.1c, re-indexed into the interface that
now exists.

**What is on screen that was not before**

| | |
|---|---|
| A rail | Files, Search, Graph (disabled, tooltip `0.3`), Settings at the foot. The active icon collapses the sidebar |
| A sidebar | Explorer toolbar — new note, new folder, sort, collapse all — the tree, and **the workspace selector** pinned below the scroll |
| A tab bar | The 0.1c tabs, with a background on the active one, `+`, and the split toggle |
| A note header | Back/forward, the title without `.md`, Source ↔ Preview, `⋮` |
| A column | 700 px, centred, the same on both sides of a split, with the same font and rhythm |
| A divider | Draggable, **and focusable, and arrow-movable** |
| A status bar | The seven states, words, characters — and nothing else |

**And the defect that started it.** Every command needed to change workspace has
existed since 0.1a; the only surface reaching them was the Welcome screen, which
disappears the moment a folder is opened. After the first open there was no way
to change folder at all.

**What was decided, and where.** Two ADRs for the scope change — 0.1d exists
(ADR-037), graph view leaves §18 for 0.3 after backlinks (ADR-038) — and seven
calls in `DECISIONS-0.1d.md`, including the three questions the milestone left
open by name: the column is a fixed maximum rather than a fifth setting, split
is horizontal only, and Welcome stays a screen.

**What the machine holds, and what it does not.** Eleven DOM tests on the menu's
keyboard path, six core tests on switching workspace, and a contrast script over
42 pairs that fails the build if any colour is written outside `:root`. That is
less than a fifth of `ACCEPTANCE-0.1d.md`, and the document says so. The rest is
the owner's, twice — once on this `.deb` and once on the next one.

The one criterion no test will ever hold is written down too: *"Alguém que usa
Obsidian todo dia abre o app e encontra tudo sem pensar. Se precisar procurar
onde troca de pasta, o marco não fechou."*

## 0.12.5 - the editor is set in the body font, because the reading was jumping

Two things the milestone's own acceptance asks for that the build did not do,
found by launching it and looking.

**Source and Preview did not share a typography.** §4.3: *"Preview: mesma
coluna, mesma tipografia — a leitura não deve 'pular' ao alternar."* The
preview was in the interface sans and the editor was entirely in JetBrains
Mono, so switching between them moved every line — two fonts at one size do not
occupy the same space, and the column that 0.12.3 carefully matched was the
only thing that did.

§5 is explicit about which way to resolve it: *"uma sans para interface e
**corpo**, uma mono para código."* A note is body text and the editor is where
it is written, so the editor is now set in `--font-body` and **code keeps the
mono** — inline spans and fenced blocks, through the highlight style. The H1
that was a large monospace heading now looks like a heading.

Both stacks became tokens, which also removed the last three places a font was
written out by hand. Nothing is downloaded: the CSP forbids a remote font, and
an application that needs the network to look right is not local-first.

**The collapse-all icon read as a close button.** `ChevronsDownUp` at 15 px is
two chevrons pointing at each other, which is an ✕ to anyone not looking for
it — in a toolbar, beside a tree, that is an invitation to lose your expansion
state on purpose. It is `ListCollapse` now.

Both were found the same way: building the `.deb`, launching it, and taking a
picture of the window. Synthetic clicks still do nothing on this machine — the
window manager refuses to raise the window and WebKit ignores events delivered
to an unfocused one, which is the same wall `ACCEPTANCE-0.1b.md` recorded — so
the session was **seeded through the core** instead, and the shell photographed
with a real note open in split.

## 0.12.4 - polish, and ACCEPTANCE-0.1d.md with the twenty-five flows re-indexed

Steps 4 and 5 of 0.1d.

**Polish.** One focus ring for every control, on `:focus-visible` so a mouse
click leaves nothing behind and a `Tab` always does. Colour transitions at
90 ms — short enough to read as a response rather than an animation, and only
on colour, because nothing that moves the layout should be animated under a
click that is on its way. `prefers-reduced-motion` turns all of it off: that is
a preference the operating system already knows and the application has no
business second-guessing. Scrollbars joined the palette. The Welcome screen —
the first thing anyone sees and the piece with the least attention — got the
same tokens and rhythm as the shell it leads into.

The selected tree row moved from `color-mix(accent)` to `--selected`, because
`color-mix()` resolves against whatever it lands on and its result is not a
token the contrast script can read — and a selected row is the surface most
likely to be carrying dim text.

And the script gained the pair it was missing: **the accent is also a
surface.** The primary button paints a label on it, and the accent had only
ever been checked as a foreground. A colour is not safe because one of its two
roles is.

**`ACCEPTANCE-0.1d.md`.** Ten areas, none ticked, plus the one that cannot be
automated — *"alguém que usa Obsidian todo dia abre o app e encontra tudo sem
pensar"* — and an automated section that says plainly it holds less than a
fifth of the rest.

The **twenty-five flows of 0.1b and 0.1c are re-indexed into it**, each with a
*was* and a *now*: `New note` moved from the top bar to the explorer toolbar,
the entry menu is reachable by `⋮` as well as right-click, search moved into
the sidebar, Settings is on the rail. The expectations are the originals word
for word; only where you press changed. Both older documents now point at the
new one and say why, because a flow whose steps describe a window that no
longer exists cannot be walked — which is what ADR-037 said when it re-indexed
them instead of ticking them where they were.

They stay ☐ in all three until the walk on the `.deb`, and then until the
walk on the one after it.

## 0.12.3 - the column, the type, and a divider you can move with the keyboard

Step 3 of 0.1d (`.continue/0.1d-interface.md` §6, §4.3, §5).

**The column.** Both panes now lay their content out in a centred column of
`--column` (700 px, D-03) with margins that grow with the window. In the editor
it is on `.cm-content` rather than on the scroller, and in the preview on the
children rather than on the container — in both cases so the **scrollbar stays
at the pane's edge** instead of sliding in to the column's. Line height, top
padding and heading scale are the same on both sides, which is what §4.3 means
by the reading not jumping when you switch.

Both also carry 40vh of bottom padding, so the last line of a note can be
scrolled to the middle of the screen instead of sitting on the floor.

**The type.** Markdown is now highlighted: H1 at 1.9em and 700, H2 at 1.5,
bold actually bold, code and links on the accent and the good colour, and the
punctuation Markdown is made of — `#`, `*`, backticks — dimmed rather than
removed. Sizes are `em`, so they scale with the font size the settings panel
controls instead of ignoring it. The syntax stays on screen: hiding it is Live
Preview, which is §18, and a bigger heading is not a step towards it.

**The editor's colours came off hard-coded hex and onto the tokens.** Four of
them — caret, gutter, active line, selection — were written in a TypeScript
object, which is exactly the blind spot `tools/contrast.sh` was given a guard
for one commit ago: the guard reads the stylesheet and could never have seen
them.

**The divider** is a `role="separator"` with a value, not a `<div>` with a
mousedown. It takes focus, the arrows move it two points at a time, `Home` and
`End` go to the limits, `Enter` and a double click even it up, and it reports
its position so a screen reader says something better than "5 pixels wide". A
drag handle reachable only by mouse is a control half the people using this
application cannot operate.

The drag listens on the document rather than on the handle — a fast drag leaves
a 5-pixel target behind long before the button comes up — and writes a CSS
custom property instead of React state, so a drag costs one style write per
mouse move rather than a re-render of a pane containing CodeMirror.

## 0.12.2 - the shell: a rail, a real sidebar, a note header, and a contrast check that found a bug in my own palette

Step 2 of 0.1d (`.continue/0.1d-interface.md` §6). Everything in its place;
the fine styling is step 3.

**The rail**, 44 px on the left: files, search, graph, and settings at the foot.
Clicking the icon of the panel already showing collapses the sidebar, which is
the only way to give the editor the whole window. Graph is rendered
**disabled with its milestone in the tooltip** — ADR-038 moved it from "out of
scope" to 0.3, and a promise with a date on it is worth more than a gap in the
rail.

**The sidebar** is one column with three parts: a toolbar that acts on the panel
(new note, new folder, sort, collapse all), the panel, and the workspace
selector pinned below the scroll. Global search moved *into* it — it used to be
a third column that pushed the editor sideways.

**The tree's context menu is now the shared `Menu`**, so it has arrows, `Escape`
and the focus return that 0.12.1's eleven tests cover. It also gained a `⋮`
button, revealed on hover and **always on focus**: hiding a control from the
keyboard is how a menu becomes mouse-only without anyone deciding it.

**The note header** carries back/forward, the centred title (file name without
`.md`), the Source/Preview toggle and a `⋮`. It sits below the tabs rather than
in a top bar because at split there are two of them, one per pane — a header in
the window chrome could not be. Back/forward is one history for the window
rather than one per tab, and D-06 says why: a tab here is a note, not a
viewport, so there is no navigation *within* one to have a history of.

**The status bar** moved right and gained words and characters. Characters are
code points, so an emoji counts once. **Nothing else is there**: a backlinks
counter needs the index that arrives at 0.3, and a counter with no data behind
it is a lie with the face of a feature (§3). Background work — the watcher's
walk — sits on the left, discreet, and disappears when it finishes.

The old top bar is gone; its diagnostics moved into Settings, which is where a
thing you look up rather than read belongs.

**`tools/contrast.sh`**, and it earned its place immediately: it failed on the
palette I had just written. The three dark levels were 1.05:1 apart — exactly
the *"visível numa tela ruim"* failure §5 names.

Two things were wrong and both were mine. `--line` was being held to WCAG's
3:1 for non-text contrast, which does not apply: 1.4.11 covers what identifies
a **control**, and a rule between two panels that are already different surfaces
identifies nothing — holding it to 3:1 means a near-white hairline brighter than
the text beside it. And the level check was a contrast *ratio*, which is the
wrong instrument near black: the formula adds 0.05 to both sides to model screen
flare, and that constant swamps the difference. My first floor of 1.15:1 was
unreachable by any palette that still reads as one tone of dark.

Levels and dividers are now checked as a **step in 8-bit sRGB** — 8/255, about
where a cheap panel stops merging two greys — and text and the focus ring keep
their WCAG ratios. The script says which number is a standard and which is this
project's own.

Then it found three more: `--disabled` at 2.15:1 was a smudge rather than the
legible-but-inert control §3 asks for, and `--fg-dim` on a selected row was
4.36:1. Both fixed in the palette.

And the hole underneath all of it: **a colour written outside `:root` is a
colour the checker cannot see.** Thirty-odd inline hexes were doing exactly
that. They are now role tokens — `--hover`, `--selected`, `--field`, `--scrim`,
the tint family — and the script fails the build if a raw hex appears below the
token block. 41 pairs checked, up from nine.

## 0.12.1 - 0.1d opens with the two ADRs and the bug: you can change folder again

Milestone 0.1d — Interface — enters the scope, and the desktop MVP becomes
`0.1a + 0.1b + 0.1c + 0.1d`. Two ADRs, in the first commit as the milestone
asks:

**ADR-037.** The interface is a milestone, not a finishing pass. The reference
is Obsidian's dark layout; the rule is that palette, spacing and structure are
free and **no theme file, stylesheet or asset is copied — everything is
rebuilt**. Icons are `lucide-react` (ISC). The twenty-five flows of 0.1b and
0.1c are re-indexed into `ACCEPTANCE-0.1d.md` rather than ticked where they are:
the steps move, the behaviour does not, and a flow whose steps no longer
describe the window is not a flow anyone can walk.

**ADR-038.** Graph view leaves §18's "out of scope until further order" and
becomes 0.3, after backlinks — a graph is a rendering of a link relation, and
backlinks are that relation. It is **not** part of 0.1d; the icon rail carries
it disabled with its milestone in the tooltip, which is the honest way to show
something that is coming.

**And the defect.** Every command needed to change workspace has existed since
0.1a — `workspace_open`, `workspace_create`, `workspace_recent`,
`workspace_close` — and the only surface that reached them was the Welcome
screen, which disappears the moment a folder is opened. After the first open
there was **no way to change folder at all**. A command with no route to the
user is a command that does not exist.

The selector lives in the sidebar footer, in a scroll-proof row: it is the one
control that has to be reachable at every moment, because it is how a user
leaves a workspace they opened by mistake. Switching is `close` then `open`, in
that order, so `close_workspace`'s `DirtyBuffers` refusal is **on** the path
rather than beside it; a dirty buffer asks, by name, in the application's own
modal — never `window.confirm`, which does nothing in a WebView.

`tests/switch.rs` — six tests over a path nothing had ever exercised, because
until now it was unreachable. They pin behaviour rather than a fix: a
store-before-adopt was written into `open_workspace` and then **removed**, because
the tests passed identically with and without it. `ARCHITECTURE.md` §4.1
describes a two-second registry debounce that is not implemented, so there is
nothing unwritten to lose — recorded as `DECISIONS-0.1d.md` D-01 rather than
pre-fixed, and the day the debounce lands those tests start failing, which is
the outcome to want.

`Menu.tsx` is the one popup the workspace selector, the note header's `⋮` and
the explorer's context menu will all be. Eleven tests, in a DOM, because focus
is the subject: a menu that keeps focus leaves a keyboard user on `<body>` with
no way back. `jsdom` and testing-library join the **dev** dependencies for it
(D-02) — `vitest` stays on `node` by default and a file opts into a DOM on its
first line.

The three questions `.continue/0.1d-interface.md` §10 left open are answered by
the rule and recorded: the editor column is a fixed maximum rather than a fifth
setting (D-03), split is horizontal only in this milestone (D-04), and Welcome
stays a screen rather than becoming an empty shell (D-05).

## 0.12.0 - artifacts on a minor bump, and a patch release that says why it is empty

The owner's call on yesterday's cost: *"9 min e 105 MB por commit de doc não se
justifica."* ADR-011 makes every commit a version and every version a Release,
and `build.yml` was packaging all of them — twelve full builds in one session,
three concurrent, with the CI job that gates the work queued behind an AppImage.

`build.yml` now builds a version whose patch component is `0`, plus any version
asked for through `workflow_dispatch`. A patch Release carries no artifacts and
**says so in its own description**, with how to get them — an empty downloads
section otherwise reads as a build that failed. The note is written once; a
marker keeps a re-run from appending it twice.

The rule is arithmetic on the version string rather than a diff of what changed.
A patch that touches the editor gets no artifacts even though the binary is
different, and a minor bump that only moves documents gets a full set. Deciding
by content means defining which paths count, keeping that list right, and
explaining an empty Release whose commit *looks* like code. The version number
is a decision the author already made; reading it is cheaper than
second-guessing it (ADR-036).

**This release is the first minor bump under the new rule**, which makes it the
first one built by it.

## 0.11.11 - one build at a time, because the burst was starving CI

An operational consequence of yesterday's release pipeline, observed rather than
predicted: every commit is a version, every version gets a Release, and
`build.yml` queued a nine-minute build for each. Three ran concurrently while
the CI job that actually gates the work sat queued behind an AppImage.

The concurrency group is now `build` with `cancel-in-progress`. A burst of
commits produces one build — the newest. What it costs is that an intermediate
version can end up with no artifacts, and that is the right trade: nobody
installs the middle of a working session, and what has to be installable is
exactly the one this rule always builds. Filling an older one in afterwards is a
manual `workflow_dispatch` with its version as the input.

Cancelling mid-run needed the completion check to get stricter. It looked for a
`.deb`, which a run cancelled halfway will have already uploaded; it now looks
for the `.SRCINFO`, which the Arch job uploads last. Every upload already used
`--clobber`, so rebuilding over a partial set is safe.

## 0.11.10 - the churn test measured the runner, not the rule

`an_index_that_is_still_building_is_not_restarted_by_a_change` was green here
and red on Ubuntu, Windows and Arch — and this time the code was right and the
test was too big.

It is the one test whose **main thread competes with the walk for the disk**: it
creates a note per iteration precisely to keep invalidating. On a two-core
runner with four other tests building corpora beside it, a 7 200-directory tree
means the walk gets no I/O and the assertion fires on a runner's contention
rather than on a restart. The evidence is in the failure itself —
`indexed: 2398, building: true` after 1 632 changes: climbing steadily, which is
exactly not what a restart looks like.

The corpus drops to 120 repositories and the ceiling rises to two minutes. The
property is size-independent, and both directions are re-verified at the new
size: 1.5 s green with the rule, and with the old rule put back,
`indexed: 0, building: true` after 6 606 changes and the full two minutes.

Two stale index lines went with it: `docs/README.md` now describes the runbook's
release section, and `.continue/README.md` no longer says the repository is at
`0.1.0`.

## 0.11.9 - the deep fixture becomes a CI criterion, not a local measurement

The criteria added at 0.11.0 build their own corpus so they can run on every
push; the 20 962-directory fixture the freeze was actually measured on was a
local `--ignored` run and nothing enforced it. Generating it costs 2.8 s, so
now CI does, on the Linux job, and the measurement is a criterion:

- `open_workspace` + `list_dir` on 20 962 directories, **under a second**;
- `start_watch` and the first `quick_open`, **under 100 ms each** — they cost
  502.72 ms and 549.88 ms before ADR-034;
- `quick_open` returns `Ok`, not `Err(PermissionDenied)`, with the mode-000
  directory in place;
- `degraded` stays `None` — one unreadable directory does not demote the
  workspace to polling.

Linux only, for the two reasons the rest of it is: the per-directory counters
are inotify's (D-10), and it is the one runner in the matrix that is not root,
which is what the Arch job taught at 0.11.3.

The whole sequence on that fixture is now **1.59 ms**, against 1 053.73 ms
before — and the "before" number had to be taken with the unreadable directory
temporarily made readable, because with it in place there was nothing to
measure: the run aborted in under a millisecond.

## 0.11.8 - the front door stops saying there is no application

`README.md` said **"Documentation only — there is no application code in this
repository yet"** while the repository built a Markdown editor, tested it on
four platforms and published a `.deb`, an AppImage and an Arch package. A
release nobody can find is not a release, and the first file anyone opens was
telling them not to look.

It now says what is built, how to install it on each of the three Linux routes,
and how to build it. It also says the thing the acceptance documents say and the
old text never had to: **nobody has walked the interface.** Every criterion so
far is an assertion about the core, and the twenty-five flows stay unticked
until a person has done them.

`docs/roadmap.md` goes from `PROPOSED` to `ACTIVE` for 0.1 only, with the three
sub-milestones and the versions they shipped in. Everything from 0.2 on is still
a specification.

## 0.11.7 - the index stopped starving itself on a workspace that keeps changing

A bug the background index introduced, found by asking what happens on a folder
that is being written to while it fills.

ADR-032 drops the quick-open list on every operation that changes the tree, and
on every reconciliation that saw an event. That was right when building the list
was a 30 ms walk inside the call. It is wrong once the walk is background work
that takes **15.8 s on `~/x`**: any folder with continuous activity in it — a
build, an `npm install`, a `git checkout` — invalidates faster than the walk can
finish, so each `Ctrl+P` restarted it from zero and quick open returned an empty
list for as long as the activity lasted.

`quick_open` now rebuilds when there is no index, or when the list is stale
**and the previous walk has finished**. The staleness is remembered rather than
dropped; the next call after the walk ends starts a fresh one, and the palette
says `building` for the whole of it.

Measured by putting the old rule back:
`QuickOpen { matches: [], indexed: 0, building: true }` after **2 919 changes**
and thirty seconds. With D-11 the same test settles in 1.4 s with the whole
workspace indexed, while the changes are still arriving.

## 0.11.6 - the watch-limit sentence is asserted; the behaviour behind it is not

The one claim in this milestone that nothing exercised. `notify` reports an
exhausted watch table as an ordinary I/O error, so errno 28 is the only thing
separating "this kernel has run out of watches" — which a `sysctl` fixes — from
"this path does not exist", which it does not. Getting that wrong costs the user
the single instruction that would have helped, so it is now asserted: errno 28
classifies as `WatchLimit` and its message carries
`fs.inotify.max_user_watches`; errno 2 does not, and must not offer a command
that would not help.

**What is still not verified is the behaviour on a full table** — keep the
watches already installed, count the remainder, do not demote the workspace.
Reaching that state means lowering `max_user_watches`, which is 1 048 576 here
against the 49 937 `~/x` needs, and the inotify sysctls are not writable from an
unprivileged user namespace on this kernel. The ENOSPC suite does exactly that
trick for a full disk; it does not work for this. Recorded as not verified in
`ACCEPTANCE-0.1b.md` §6 rather than left to look tested.

## 0.11.5 - the folder that froze it, measured on the folder that froze it

`fixtures/deep` is a reconstruction. `~/x` is the original, and
`deep.rs::where_the_time_goes_on_a_real_folder` now measures it directly, behind
`NOTES_DEEP_ROOT`. Nothing in it writes to the folder: `open_workspace` reads,
and the case probe is read-only by construction (scope §2.3).

```
root:              /home/samir/x
open_workspace:        0.42 ms
list root:             0.17 ms   (44 entries)
start_watch:           0.17 ms   (degraded: None)
quick_open first:      0.05 ms   (0 matches, building true, 0 indexed)
to a usable tree:      0.59 ms
watch walk done:    7258.65 ms   dirs 49937 · unreadable 1 · over_limit 0
index done:        15756.08 ms   (56622 notes, 1 unreadable)
```

Over two minutes to **0.59 ms**. The two walks that used to cost it are 7.3 s
and 15.8 s of background work, with the window usable throughout.

The `unreadable: 1` is `.../www/web1/ead` — the directory whose
`Permission denied (os error 13)` was in the banner. It is a number now; it used
to stop the workspace being watched at all, and to make `quick_open` return
nothing for the whole folder.

`over_limit: 0` because this machine's `max_user_watches` is 1 048 576 and the
folder needs 49 937. A default Linux ships 8 192 or 65 536, where the same
folder leaves tens of thousands over the limit — the state the banner exists to
name, and the one thing in this milestone that nothing has exercised.

56 622 notes indexed under `~/x`, most of them inside `node_modules/`. That is
D-08's argument as a number: hiding the folder by name would hide all of them.

## 0.11.4 - the walk is actually cancellable, and the numbers moved to the banner

Two gaps between what ADR-034 says and what 0.11.0 shipped.

**"Cancellable" was true of the quick-open index and not of the watcher.**
`PathIndex` stops when it is dropped; the watcher's walk ran to completion
whatever happened to the `Watch`, so closing a workspace or opening another left
a thread installing inotify watches on a folder nobody had open — minutes of it
on a large tree. `add_watches_below` now checks the stop channel once per
directory, which is the granularity it already works at.

Asserted by what it does rather than by a thread's death, which is not
observable: `Watch::counters()` hands out the live counters, the test drops the
`Watch` three directories into an 8 000-directory walk and reads the count it
stopped at. Removing the check again fails it — *"the walk stopped where it was
rather than finishing: 8001 directories"*.

**The over-limit and unreadable counts moved from the status bar to a banner.**
The rule the milestone set is that a full watch table degrades only the excess
and **says the number**; a count in the corner of a status bar is not something
a user can act on. The banner names how many directories did not fit and the
`sysctl` that raises the limit, and separately how many folders could not be
read. What stays in the status bar is the walk's progress, which is transient
and gone the moment it ends — the one reading that would be noise as a banner.

## 0.11.3 - two tests that asserted about the runner instead of the code

The 0.11.0 criteria were green here and red on two of the four CI platforms, and
in both cases the test was wrong rather than the code.

**Arch, as root.** The container job runs the suite as root, and root reads a
mode-000 directory anyway — `CAP_DAC_OVERRIDE`. A test about *skipping an
unreadable directory* has nothing to exercise there, so it asserted that a
directory it could read had been skipped. It now probes first —
`permissions_are_enforced_here()` creates a mode-000 directory and checks
whether reading it actually fails — and skips with a reason when it does not.
A uid check would have been the same test written to guess; this asks.

**macOS.** `an_unreadable_directory_does_not_demote_the_workspace` asserted the
per-directory counters, which 0.11.1 made Linux-only on purpose: FSEvents
watches the subtree from one handle and never reads the tree, so it cannot meet
an unreadable directory. The half that is universal — the workspace is still
watched, `degraded` is `None` — stays universal; the counting is guarded.

The two edits that missed in 0.11.1 missed for one reason: they were written
against the file as it read before `cargo fmt` split the assertions across
lines, and the replacement was made without checking that it had matched.

## 0.11.2 - the Linux release: .deb, AppImage, tarball and an AUR package that was actually built

`ARCHITECTURE.md` §15 has described this since 0.1a and none of it existed.
Now it does, and all of it was run before it was committed.

**`build.yml`** builds the artifacts and attaches them to the Release
`release.yml` already publishes. Two workflows on purpose: publishing a Release
must not wait on, or be failed by, a compiler — a broken build should leave a
Release with notes rather than no Release. The trigger is `workflow_run` rather
than `on: release`, because `release.yml` creates the Release with the built-in
`GITHUB_TOKEN` and GitHub fires no workflow events for what a `GITHUB_TOKEN`
did; an `on: release` job here would simply never have run.

**Linux**: `.deb` and AppImage from the Tauri bundler, on `ubuntu-22.04` rather
than `ubuntu-latest` — a `.deb` links against the glibc it was built on, so the
oldest supported runner is the widest audience.

**Arch** (ADR-023): `packaging/aur/notes-bin/PKGBUILD.in` plus
`gen-pkgbuild.sh`, and a job that runs a real `makepkg` in an `archlinux:latest`
container against the tarball the previous job produced — then installs the
package and checks `ldd` resolves. Not a lint of a PKGBUILD: a package that
builds nowhere but the maintainer's machine is not a release target. The
tarball is unpacked from the `.deb` rather than assembled, so the `.desktop`
entry and the icon set are the ones the bundler produced and not a second copy
that drifts.

**macOS and Windows are written and disabled** (ADR-024), each behind `if:
false` with the list of what is missing: an Apple Developer membership and a
Developer ID certificate for notarisation; an OV code-signing certificate for
SmartScreen. Neither is engineering. A job that does not exist is a job nobody
can cost.

**ADR-035 — the version is stamped, not maintained twice.** `tauri.conf.json`
said `0.1.0` while `version.md` said `0.11.1`; a package attached to Release
`0.11.1` calling itself `0.1.0` cannot be matched to the code that produced it.
`tools/stamp-version.sh` writes `version.md`'s version at build time, the
committed value is `0.0.0`, and CI and `tools/check.sh` both fail on anything
else. The `PKGBUILD` is generated the same way, checksum included.

Two things the first build got wrong and this one does not: the binary was
installed as `usr/bin/notes-app` — the crate name, an artefact of the workspace
layout rather than the name of the program — fixed with `mainBinaryName`; and
`Depends:` listed `libwebkit2gtk-4.1-0` and `libgtk-3-0` twice, because Tauri
already derives them.

Verified end to end on this machine before committing: the `.deb` builds and
carries the right paths, the AppImage builds, the tarball unpacks from the
`.deb`, and `makepkg` in a real `archlinux:latest` container built, installed
and resolved a `notes-bin` package from a binary compiled on Debian 13.

## 0.11.1 - native_id on Windows, and the watcher stops being one shape for three platforms

**D-24 closes.** `native_id` returned `None` on Windows from 0.1a because the
standard library's `volume_serial_number` and `file_index` are behind the
unstable `windows_by_handle` feature — the Windows job did not fail a test, it
failed to build. It now reads the same two numbers through
`GetFileInformationByHandle` (`windows-sys`, one target-gated dependency, one
call): `access_mode(0)` so a file another process holds open still answers,
`FILE_FLAG_BACKUP_SEMANTICS` so a directory can be opened at all, and
`FILE_FLAG_OPEN_REPARSE_POINT` so a symlink reports its own identity rather
than its target's — matching the `symlink_metadata` the rest of `Stat` is built
from. `Caps::LOCAL.native_id` is `cfg!(any(unix, windows))`, which is what
`ARCHITECTURE.md` §11's matrix has promised for NTFS all along.

Because the id costs an opened handle on Windows, it is filled in by `stat` and
**not** by `list`: `Entry` carries none, and identity correlation asks one path
at a time. Seven tests in `crates/notes-fs/tests/identity.rs` run on all three
platforms in CI — the capability agrees with the value, a rename keeps the id,
identical bytes do not share one, a directory has one, and an atomic replace
produces a new one and says so in the `Stat` it returns.

**And a correction to 0.11.0.** That commit moved the watcher to one watch per
directory on every platform. That is right on Linux, where an inotify descriptor
covers exactly one directory and `notify`'s recursive mode is a walk it does for
you. It is wrong everywhere else: FSEvents watches a subtree from one handle and
`ReadDirectoryChangesW` takes a `bWatchSubtree` flag, so the walk would have
replaced an O(1) call with 20 000 kernel objects on the deep fixture and
hundreds of thousands on the folder that started all this — the same mistake as
the freeze, introduced by the fix for it.

`PER_DIRECTORY` is now `cfg!(target_os = "linux")`. The two hazards the walk
handles are Linux's too: a recursive add failing whole on an unreadable
directory is inotify enumerating, and `max_user_watches` is an inotify sysctl.
`WATCH_SKIP` applies only where there is a watch table to protect (D-10).

## 0.11.0 - the tree in under a second, and two walks moved off the critical path

Opening `~/x` — around 160 repositories with `node_modules/`, `target/` and
`.git/` — froze the Welcome screen for over two minutes, with a banner naming
one unreadable subdirectory. That is not a notes workload, and it does not have
to be: the application may not freeze on any folder.

**Measured first.** `tools/gen-deep.sh` builds the same shape — 20 962
directories, with a mode-000 directory and a symlink loop in it — and
`crates/notes-core/tests/deep.rs` times each step of opening it:

```
open_workspace:        0.70 ms
list root:             0.43 ms   (160 entries)
start_watch:         502.72 ms
quick_open first:    549.88 ms
to a usable tree:      1.13 ms
```

The tree costs a millisecond on 21 000 directories, because it is lazy. The
freeze was `start_watch` and `quick_open`, each walking the whole tree inside a
`#[tauri::command]` holding `Mutex<WorkspaceService>` — so `tree_list` did not
run slowly, it did not run at all until they finished. The fixture also found a
second bug that had nothing to do with time: with the mode-000 directory in
place, `quick_open` returned `Err(PermissionDenied)` for the entire workspace,
and `notify`'s recursive add did the same to the watcher, demoting the whole
folder to polling because of one directory.

**The rule, now an acceptance criterion (ADR-034).** `workspace_open` returns and
the tree appears in under one second at any size. Everything that needs the whole
tree runs on its own thread, is cancellable, and reports progress to the status
bar: the watcher's per-directory walk (`notes-fs::watch`) and quick open's path
list (the new `notes-core::index`). Both use an explicit stack and
`symlink_metadata`, so a symlink loop cannot be entered. Both count and skip a
directory they cannot read. A full watch table degrades **only the excess** —
the watches already installed keep working, the remainder is counted, and the
banner names the number and the `sysctl`.

`quick_open` now returns `QuickOpen { matches, indexed, building, unreadable }`
and answers from a partial index while it fills; the palette says *"still
indexing — N notes so far"* rather than "nothing matches". The status bar shows
the watcher's coverage while it walks.

**`node_modules/` and `target/` do not go into the default ignores** (D-08). They
hold real Markdown, and hiding a folder by name is the application deciding which
of the user's files are real. They go into the watcher's skip list instead, which
is a different list answering a different question — a watch is a finite kernel
resource, visibility is not. Changes inside a skipped directory still arrive
through the 5 s scan.

Three new automated criteria, in CI rather than behind `--ignored`, over a corpus
each test builds: the tree under a second on 2 160 directories; `start_watch` and
the first `quick_open` each returning in under a fifth of the walk they replace,
over 7 200 directories. The assertion is a ratio against the walk measured in the
same test rather than a millisecond budget, because at this size a synchronous
walk costs ~30 ms and any absolute budget worth writing would let it through.
Both were verified by putting the regression back: the inline walk fails them.

`fixtures/large` could never have caught this. It is 10 000 notes, flat, and
lists in 37 ms. The axis that broke was directories.

## 0.10.3 - milestone 0.0 closes on this machine, and the queue drops three rows

The owner ran it without the environment variable and then **switched the failure
back on**: with `NOTES_NO_DMABUF_WORKAROUND=1` the GBM error returns. That was
the control the Debian section was missing — until it was run, "the workaround
fixed it" was inference, and now the failure has been turned off and on again.
The section is closed.

Three rows leave `.continue/`. Dependabot #1 was merged at `0.9.6`, and
`PROGRESS-0.1b.md` describes where a milestone stopped that shipped at `0.9.0` —
both were items the `QUEUE-RULE` says should have gone with the commit that
carried the work. The repodocs skeleton defect leaves for a different reason: it
is **not this repository's item**. It is a defect in repodocs' skeleton, fixed
here at `0.1.0` and still shipping from there to every new repository, so it is
recorded in "where things went" pointing at the repository that can fix it rather
than sitting in a queue that cannot.

## 0.10.2 - the record catches up with the cause

Three documents said something the run at `0.10.1` disproved.

**ADR-033** amends ADR-022. The Wayland half of its condition was wrong, and the
log is quoted in full as the evidence rather than summarised. It records what the
change costs — every Linux machine with the proprietary driver now turns the
DMA-BUF renderer off, X11 included, which is a real performance cost on hardware
where the bug may never have shown — and why that is the right side of the
trade: applying it needlessly is slower compositing, not applying it is no
window. It also says what it does **not** claim: whether the original Wayland
black-window reports share this mechanism is not established, and ADR-022's
account of those is left standing.

**D-20 is marked resolved and wrong.** Its reading — a GTK file chooser taking
its parent down — fitted the evidence and was not the cause, and the reason is
named: every run behind it had `WEBKIT_DISABLE_DMABUF_RENDERER` already exported
in the owner's shell, so the workaround never ran and its absence could not be
observed. A masked symptom produces a plausible mechanism. The GTK hypothesis and
the portal workaround are left as written rather than edited away, because a
decision log that deletes its wrong turns stops being evidence of how the
conclusion was reached.

**`SPIKE-0.0.md` had a fabricated line.** It reported `nvidia false` for this
machine and concluded criterion 1 could not be exercised here. The machine has a
GTX 1060 with all four proprietary modules loaded and `/proc/driver/nvidia/version`
present; the detection said `true` all along, and what was false was the
document. It had been written from expectation rather than from a run, and that
is the failure mode the whole spike document exists to prevent.

Debian 13 / X11 / NVIDIA is now a checklist section of its own with both boxes
answered — the failure reproduced with the old rule, and fixed by the new one —
plus one box left open on purpose: turning the workaround `off` should bring the
failure back, and until someone sees that, "the workaround fixed it" is inference
rather than observation. The Arch boxes stop asserting `session wayland`, since
the session is reported and no longer required.

`ACCEPTANCE-0.1b.md` and `ACCEPTANCE-0.1c.md` are untouched, as instructed.

## 0.10.1 - the dmabuf rule required Wayland, and the failure never did

The window that disappeared on *Open Folder* was found, and it was not the file
chooser. Run without the environment variable that had been masking it, on
Debian 13 / X11 / NVIDIA:

```
[notes] dmabuf: not needed — session is not wayland
src/nv_gbm.c:288: GBM-DRV error (nv_gbm_create_device_native): …failed (ret=-1)
KMS: DRM_IOCTL_MODE_CREATE_DUMB failed: Permission denied
Failed to create GBM buffer of size 1100x720: Permission denied
[notes] window main: close requested
[notes] window main: destroyed
```

**The workaround declined to apply, and one line later the reason it exists
happened.** WebKitGTK has used the DMA-BUF renderer on **X11 since 2.42**; the
fault is in NVIDIA's GBM, not in a compositor, so requiring Wayland was checking
the wrong thing. `decide` no longer takes the display server at all: on Linux,
the proprietary NVIDIA driver is the whole condition.

`nouveau` does **not** count, and the function says how it is told apart rather
than matching a name: `/proc/driver/nvidia/version` is created by the
proprietary kernel module and by nothing else, `/sys/module/nvidia/` is that
module's own sysfs directory while nouveau's is `nouveau`, and `nvidia-smi` is a
weaker hint that nouveau never ships. Nouveau's GBM works, and turning the
renderer off there would cost compositing performance for nothing. It is reported
in the diagnostics beside the proprietary flag, so the panel shows which one is
loaded.

The six tests become nine, and the one that mattered flipped: *"skips X11 even
with NVIDIA"* — an assertion of the bug — is now **"applies on X11 with
NVIDIA"**. `session_kind()` keeps a test of its own because the diagnostics still
report it; it just no longer decides anything.

Verified on the machine that produced the failure, without the variable:
`dmabuf: applied — proprietary nvidia driver detected`, no GBM error, and the
window renders.

**Two of this repository's own claims were wrong and are corrected by it.** The
instrumentation added at `0.9.5` is what named the event — `close requested` then
`destroyed` — and D-20's reading of the evidence, that a GTK file chooser was
taking its parent down, was a plausible mechanism built on a false premise: the
run that produced it had the variable set, so the workaround never ran and the
comparison was never made. And `docs/SPIKE-0.0.md` recorded *"nvidia false"* for
this machine, which has a GTX 1060 with the proprietary modules loaded — that
line was written from expectation rather than from a run.

## 0.10.0 - milestone 0.1c ships, and the MVP desktop is complete

`0.1a + 0.1b + 0.1c` is the desktop MVP of `SCOPE_final.md` §17.

**Both criteria are met, and both were measured rather than asserted.** The first
result over 10 000 notes and 197 MiB arrives in **11.4 ms** against a ceiling of
500 ms, and cancelling returns in **650 ns**. The restart criterion is automated
on both sides of the IPC, because it spans both: five tests in `notes-core` prove
tabs, the active tab and the cursor survive a restart through a *different*
service over the same data directory, and twenty in the store prove it puts them
back.

Three decisions are promoted to ADRs:

**ADR-030** — tabs are a list *beside* the editor, not a second document model.
The editor holds one loaded document and all of 0.1a and 0.1b is written against
that: the write protocol, the stale-save guard, the draft rules, the conflict
state. Making it hold a map to gain a tab strip would put every one of those back
in play for a navigation feature, when two notes are never visible at once. The
cost is stated: switching tabs re-reads from disk, and the moment two documents
must be visible the decision is to be revisited rather than worked around.

**ADR-031** — global search is a scan the core owns and the frontend **polls**,
the same way it polls reconciliation. `ARCHITECTURE.md` §7.2 had sketched events;
two delivery mechanisms for two streams of the same kind is one more than this
application needs. And the scanner does not retire when FTS5 arrives: §10
requires literal, words and regex to keep their names, and the index only takes
over *words*.

**ADR-032** — quick open matches a cached path list that the tree invalidates.
Walking 10 000 notes is fine once and ruinous per keystroke; a stale list offers
a note that is not there, so every create, rename, move, duplicate, delete and
reconciliation tick drops it. Coarse on purpose.

**`notes-index`, SQLite and the `registry.db` move are not here**, and that was a
stop rather than a preference. The instruction that opened the milestone asked
for them; §17 puts them at 0.2, §10 says the 0.1c search is a scan and that FTS5
takes over word search at 0.2, and **ADR-015 is `ACTIVE`** saying the registry
moves at 0.2. Building them would have contradicted an ACTIVE ADR and made this
milestone's own search criterion untestable as written. `DECISIONS-0.1c.md` D-01
records it with the alternative: an ADR superseding ADR-015 and an edit to the
scope, in that order.

One gap the acceptance document found before a user could: **C8 says clicking a
search hit opens the note *at that line*, and the panel only opened the note.**
Writing the row first is what surfaced it. `openAt` now sets the target before
the note opens — so a fresh view mounts on it — and bumps a counter for the case
where the note is already on screen and the view will not rebuild.

`ACCEPTANCE-0.1c.md` has existed since the milestone's first commit with its
thirteen interface rows, **and not one of them is ticked.** A screenshot showed
tabs, the active tab, the workspace and Split all restored from a seeded session;
that is written down as evidence and explicitly not as a tick, because a caret
position is not visible in a screenshot and nobody has clicked anything.

## 0.9.11 - tabs, quick open, workspace search, the command palette and settings

The interface half of milestone 0.1c.

**Tabs are a separate store, and that is the decision worth stating.** The editor
holds exactly one loaded document and all of 0.1a and 0.1b is written against
that; making every consumer tab-aware to gain a tab strip would put the write
protocol back in play for a navigation feature. So the new store owns the *list*
and the editor keeps owning the *document*. A tab carries only what has to
survive a restart — path, identity, cursor, scroll — and the buffer stays where
it was.

Leaving a tab is not a new rule either: a dirty note is **flushed** and a note in
conflict writes its **draft** instead, which is what `ARCHITECTURE.md` §5 already
says happens when a buffer stops being looked at.

The cursor is the part of the restart criterion that is easy to lose, because it
can only be applied *after* the editor has mounted the document — a position in a
document that does not exist yet means nothing. So the editor reports the caret
on every selection change and asks the tab store for one when it builds a view,
and the store suppresses reports while a restore is in flight so a freshly
mounted editor does not overwrite the position being restored.

**Quick open and the command palette are one surface**, because filter-arrow-
`Enter` over different rows is one interaction. **Global search is not**, and is a
panel rather than a modal: its results are something you work through, not
something you pick from. It polls the core the way reconciliation does, and says
two things out loud that scope §10 requires — that it reads **what is on disk**,
with an explicit warning when the open note has unsaved changes, and that a
truncated list is the first N rather than all of them.

Settings apply as they are changed, with no Save button, for the same reason a
note has none: a panel that can be closed with unsaved changes is a way to lose
them. Font size, line numbers, wrapping and tab size are CodeMirror *extensions*,
so each one rebuilds the view — they are in the effect's dependency list rather
than applied to a live one, which is the honest way to say it.

Thirty-eight new strings, in both catalogues, and CI still fails if they diverge.

## 0.9.10 - milestone 0.1c starts with search in the core, and its acceptance document

**First result in `fixtures/large` in 11.4 ms, cancel in 650 ns** — two orders of
magnitude under the criterion, measured over 10 000 notes and 197 MiB.

The shape is what makes it hold rather than the language: the walk is parallel,
hits are pushed **as they are found** instead of collected and returned at the
end, and every worker reads the cancel flag before each file — so cancelling is
bounded by one file, not by the workspace. Dropping a `Search` cancels it, which
is why typing a second query cannot leave the first one scanning 197 MiB for
nobody.

Quick open is deliberately a **different thing** and not a cheap query over the
same scanner: it matches paths from a list held in memory and never opens a
file. The list is built once and dropped whenever the tree changes shape — every
create, rename, move, duplicate, delete, and any reconciliation that saw a file
appear or vanish. Rebuilding it for ten thousand notes costs tens of
milliseconds, which is fine once and ruinous per keystroke. Its scoring is small
and explainable rather than clever: a subsequence, a bonus for consecutive
characters and for landing at the start of a segment, and the file name ranked
ahead of the directory, because `Ctrl+P` is how someone reaches for a file they
can name.

Sixteen tests cover what the timing does not: a literal query is **not** read as
a pattern (`(a.b)` finds `(a.b)`), regex mode is separate and named, case
sensitivity is opt-in, an invalid pattern is refused instead of scanning for
nothing, only notes are searched, `.git/` is never a hit, and — scope §10 —
**search reads the disk, so a buffer typed and not saved is not reported as
found.** A test asserts exactly that, because it is the fact the interface has to
tell the user rather than let them infer.

`docs/ACCEPTANCE-0.1c.md` exists **from this first commit**, with its "verified
in the running app" section already written and **thirteen rows, none ticked**.
0.1b shipped five green criteria over six dead flows because every criterion was
an assertion about the core; a section that only appears once the work is
finished is a section that agrees with whatever was built.

`notes-index`, SQLite, FTS5 and the `registry.db` move are **not** in this
milestone. §17 puts them at 0.2, §10 says the 0.1c search is a scan and that FTS5
takes over word search at 0.2, and ADR-015 is `ACTIVE` saying the registry moves
at 0.2. The acceptance document says so where a reader will look for it.

## 0.9.9 - the contracts job ran a suite twice and threw away the reason it failed

CI went red on `contracts` while `rust (ubuntu-latest)` — which runs the same
tests properly, with system dependencies and a cache — went green. The failure
was `notes-core --test reconcile`, and the log said nothing beyond *"test
failed"*, because the step ends in `>/dev/null`. **A step that discards its
output has thrown away exactly the thing that is worth having at the only moment
it matters**, and I wrote that line.

The output is kept now. And the step stops running the integration suites at all:
its purpose is to regenerate the TypeScript and diff it, `#[ts(export)]` emits
its writer as a **lib** test, so `--lib` still produces all fifty-one types.
Running the integration tests there duplicated a job that already exists and
bought nothing but a second chance to be flaky — which is what it spent.

The `reconcile` suite passed eight consecutive runs locally, so what is fixed
here is the duplication and the missing diagnostic, not the flake. If it is real
it will now surface in the job built to run it, with output attached. The likely
mechanism is written down rather than guessed at in silence: those tests assert
against a self-write expectation with a **two-second wall-clock TTL**
(`reconcile.rs`), and a cold, loaded runner is where a wall clock in a test first
disagrees with the machine that wrote it.

## 0.9.8 - what the acceptance document could not see: the interface

Every 0.1b criterion is an assertion about `notes-core`, and all five were met
while **six flows of the same milestone were dead** behind a dialog the WebView
does not have. A criterion satisfied in the core says nothing about the
interface. `ACCEPTANCE-0.1b.md` now has a section that says so and keeps the two
apart.

**Six things are marked verified**, because they were watched on screen on
Debian 13 / X11: the Welcome screen paints, the last workspace restores with no
dialog at all, the tree lists and marks notes from non-notes, a note opens into
CodeMirror with highlighting, **Split renders the preview beside the source** —
`notes-markdown` through the IPC, doing its job — and the status bar reports
`✓ saved`.

**Twelve are marked not verified, and none is ticked.** The six dialog flows, the
three view modes, the conflict compare screen, the three resolutions and in-file
search. The reason is the machine, not a judgement about the code: this window
manager will not raise the application window — `xdotool windowactivate` returns
`_NET_ACTIVE_WINDOW failed`, and `windowraise` and `wmctrl -a` do nothing — and
WebKit ignores synthetic input delivered to an unfocused window. **The window can
be photographed and cannot be driven.** Each step is written out so a person can
walk it, and an unticked box means a flow nobody has seen work.

`src/app/dialog.test.ts` closes the part a machine can: eleven tests over the
contract those flows depend on. That a request resolves at all; that cancelling
gives `null` for text and `false` for a confirm; that **the empty string survives
as an answer** instead of collapsing into a cancellation, which is what *move to
the workspace root* is; that the validator refuses before the core is asked; and
that a second request cancels the first rather than stacking, so no caller is
left awaiting a promise nobody settles.

Said plainly in the document, because it is the honest limit: a dialog that
resolves correctly and never renders passes every one of those tests. The
machine-checkable half is checked; the other half needs eyes.

## 0.9.7 - the other five checkouts the Dependabot PR could not have seen

`#1` was opened at 18:42 on 07/09 and `ci.yml` was written at `0.7.0`, two hours
later. So merging it bumped `release.yml` and left the five checkouts in the file
that did not exist yet — the repository ended with two versions of one action,
which is worse than one old version because nothing reports it.

## 0.9.6 - the three things milestone 0.1a left in the queue

Housekeeping, and one of the three is a rule this repository wrote about itself
and then broke.

**The scaffold row leaves the queue.** *"Scaffold milestone 0.1 — the Cargo
workspace, `apps/notes-app/`, the first crates"* has described something that
exists since `0.7.4`. The `QUEUE-RULE` says a document leaves when the thing it
describes exists, and that removing it is **the last step of the commit that
carries the work** — never a step of its own. It became a step of its own because
`.continue/` was closed to that milestone's work, which is the right instruction
and this is its cost, paid late.

**`.continue/ARCHITECTURE.md` says on its first line that it is superseded** and
names `docs/ARCHITECTURE.md`. It opened with *"PROPOSTA, aguardando revisão"* —
a document that had been answered months of commits ago still asking to be read
as current. Kept rather than deleted, because it is where the questions were
asked and its §5 is the list the live document answered; a status line is the
difference between a record and a trap.

**Dependabot #1 is merged**: `actions/checkout` 5 → 7, open since the repository
was created.

## 0.9.5 - the window that vanishes: instrumented, and one wrong claim withdrawn

The owner clicked *Open Folder…* and the window disappeared. The process exited
**`0`** with an empty `stderr` — so **not a crash**: no panic, no signal. Tauri
ends its loop when the last window is gone, which means the window was destroyed
and the application shut down normally. That is what a parent following its child
dialog down looks like from outside.

The dependency tree agrees with that reading and is stated as evidence rather
than as a conclusion: `ashpd` is absent, so `rfd` is on the **GTK3 backend**, not
the portal; it pulls `raw-window-handle`, so the chooser is parented
`transient-for` to the Tauri window; and the XDG portal is installed and running
on this machine but unused. A GTK3 chooser parented to the `GtkWindow` that hosts
the WebView, in one main loop.

**It did not reproduce, and an earlier claim that it had is withdrawn here.** The
window manager refuses to raise the window — `xdotool windowactivate` returns
`_NET_ACTIVE_WINDOW failed`, `windowraise` and `wmctrl -a` do nothing — so
synthetic clicks were landing on whatever was in front. Two runs that opened the
chooser programmatically both survived. A mechanism consistent with the evidence
is not a proven one, and swapping the dialog backend to fix a failure that cannot
be triggered on demand leaves nothing to verify against.

So the deliverable is the instrumentation: the window lifecycle is logged, and
`CloseRequested` and `Destroyed` answer different questions that are
indistinguishable from outside the process — something *asked* the window to
close, or it was destroyed outright. The next occurrence names which. The
workaround is written out in `docs/DECISIONS-0.1b.md` D-20 with its costs, so it
is not rediscovered and not applied blind.

One finding invalidates a different test. The owner's shell already exports
`WEBKIT_DISABLE_DMABUF_RENDERER`, and `linux.rs` correctly refuses to override a
value the user set — every run logged *"left alone — already set"*. **Milestone
0.0's first acceptance criterion was not exercised by any of these runs**, and
`docs/SPIKE-0.0.md` now says to unset the variable before answering that box.

## 0.9.4 - the six flows behind a dialog the WebView does not have

`window.prompt` in five places and `window.confirm` in one: new note, new
folder, the workspace name, rename, move and delete. **Those are a browser's
blocking script dialogs, and the WebView this ships in is not a browser** —
WebKitGTK, WKWebView and WebView2 each answer somewhere between "does nothing"
and "blocks the WebView's own loop". Behind one of them a flow is dead without a
sound.

Six flows of the milestone that just shipped were behind one, and **no test could
have caught it**: every 0.1b criterion is an assertion about `notes-core`, and
these live only in the interface. `0.9.0` said it in one line — *nobody has
launched the window* — and it took launching it to find them.

They are replaced by the application's own modal: one surface, one at a time,
promise-based, Escape cancels and Enter confirms because those are the keys the
dialogs it replaces already taught. Focus moves in on open and **returns to
whatever had it on close**, since a modal that strands keyboard navigation is a
regression in an application that is keyboard-first. The text variant validates
before resolving, so an empty name is refused in the dialog rather than by a
round trip to the core.

The native file picker stays native. Choosing a folder is the operating system's
job, and that is the one dialog `@tauri-apps/plugin-dialog` should own.

**`tools/no-blocking-dialogs.sh` fails the build if they come back**, in
`npm run lint`, in `npm run build`, in `tools/check.sh` and in CI. It has **no
exclusions** — which is why the file that documents the ban does not spell the
tokens, rather than exempting itself. The rule was checked by putting one back:
it bit.

## 0.9.3 - the git hooks are regenerated from repodocs

Both hooks of the standard are rewritten from repodocs, and `tools/release.sh`
with them when it came from there. `commit-msg` checks the shape of the subject
(`X.Y.Z - description`), refuses a Conventional Commits prefix and a vague
message, **and checks that the subject's `X.Y.Z` is the version this commit
carries in `version.md`**. `pre-push` compares the local `version.md` against
the remote default branch for a repeated or a backwards version — **only when
the push actually updates that branch**, so a branch deletion, a tag and a topic
branch pass through.

The hook does **not** check the language and could not: what it measures is the
shape and the number.

Escape hatch, declared in both: `NOTES_NO_HOOK=1`. In a fresh clone, enable them with
`git config core.hooksPath tools/git-hooks`.

## 0.3.2 - the queue rule arrives as a regenerated block, and stops being local

This repository decided two things on the day its queue was emptied and
restored: an item leaves `.continue/` only when the thing has been built
([ADR-009](docs/decisions.md)), and the queue is written in Portuguese
([ADR-010](docs/decisions.md)). Both were written as **local exceptions**, placed
deliberately outside the marked echo blocks so a fleet pass would not erase them.

The fleet adopted both the same day, as ADR-021 and ADR-022 in
[samirhvbr/repodocs](https://github.com/samirhvbr/repodocs). What was an
exception is the norm, so keeping a local copy of it would be the thing the
standard forbids: one rule with two sources, and no way to tell which is stale.

The rule now arrives in the new **`QUEUE-RULE`** block — the single exit
condition, the definition of *produce*, the bound on the half-a-page rule that
authorised the deletion in the first place, and the sentence that is the actual
instruction: **never empty this folder as tidying**. `LANGUAGE-RULE` and
`COMMIT-RULE` are regenerated in the same pass; the language block now names
three carve-outs, the third being this queue.

Why the block matters more than the correction it carries: on 07/09/2026, of the
52 repositories in the fleet, **2** carried any version of the queue rule and
**35** never mention `.continue/` in their agent instructions. It had never been
an echo block — it lived in the skeleton's `CLAUDE.md`, which is copied once at
creation and never regenerated. This repository was created from that skeleton
hours before the fix, which is precisely why the fix had to become something that
travels.

The two local ADRs stay as the record of **where** the decision was made, each
carrying a note that the fleet adopted it. The block is the source if they ever
disagree. Two details this repository holds that the fleet rule does not spell
out survive in prose: `.continue/README.md` is the folder's index and stays
English, and writing the `docs/` page in English is part of checking that the
thing was actually built.

## 0.2.0 - record the product scope and roadmap in docs/

The scope arrived as a 1 338-line draft in `.continue/`, written in Portuguese.
Two rules in this repository say it cannot stay there: a queue item that needs
half a page belongs in `docs/` with a pointer left behind, and everything in the
repository is written in English (US). This commit lands the first half of that
conversion — [docs/product.md](docs/product.md) and
[docs/roadmap.md](docs/roadmap.md).

`product.md` is the definition: local-first, a user-chosen folder as the
workspace, `.md` files on the filesystem as the source of truth, one dark theme,
CodeMirror 6, Source/Preview/Split with Live Preview explicitly deferred, and the
list of what the first version does not do. The promise it exists to protect is
that the files belong to the user rather than to the application — everything
else in the document is downstream of it.

`roadmap.md` is the order: seven product milestones from a desktop editor to an
MCP server. Its ordering constraint is that **each stage is useful on its own** —
someone who stops receiving updates after the first one still has a working
Markdown editor. It also states in its own header that its stage numbers are
product milestones and not repository versions, because `0.3` there and `0.3.0`
in `version.md` are otherwise going to be read as the same thing.

This is a `Y` bump rather than a `Z`: the repository went from having no product
definition to having one, and every later decision is measured against it.

## 0.2.0 - record the architecture in docs/

[docs/architecture.md](docs/architecture.md), the second half of the scope
conversion. It opens with the layering rule — Markdown is the source of truth,
SQLite is index and cache, the server is sync, REST is integrations, MCP is
agents — because that is the rule every later proposal gets checked against, and
the two forbidden shapes (SQLite as the only copy of a note; a proprietary
format with a Markdown export bolted on afterwards) are written down as
forbidden rather than left to be inferred.

Two things in the draft contradicted each other and are resolved here. The
`apps/` + `crates/` + `server/` layout and the `src/` + `src-tauri/` layout are
not two proposals: the second is what lives *inside* `apps/notes-app/`. The page
states both levels together, and adds the rule that makes the split worth
anything — **the Rust logic lives in `crates/`, and `src-tauri/` stays a thin
shell with no business logic**, which is what lets `server/` reuse the core at
milestone 0.5 instead of extracting it under pressure.

The filesystem abstraction is documented as existing from milestone 0.1, when it
will have exactly one adapter behind it. That looks like premature generality, so
the page carries the reason inline: "a folder the user picked" is a desktop
concept that iOS does not have, and finding that out after the UI has been
written against local paths is a UI rewrite.

The sync section states the constraint that shapes the data model years before
sync is built — `modified_at` alone cannot synchronise anything, because clocks
disagree, filesystems round timestamps differently, and a restored backup
rewrites them all.

## 0.2.0 - record the founding decisions as ADRs

Eight ADRs in [docs/decisions.md](docs/decisions.md), replacing the skeleton's
template. They exist so that the expensive parts of the scope are not
re-litigated by the next session — each one carries the reason and, more
importantly, the cost.

ADR-001 is the load-bearing one: Markdown files on the filesystem are the source
of truth, with no proprietary format at any point. It is recorded with what it
gives up — sync gets harder, indexing must be incremental, writes must be atomic
because the file is the only copy — because a decision that lists only benefits
has not been thought through.

The rest: Tauri 2 over Electron and Flutter, with the platform-webview tax
stated; Rust logic in `crates/` with a thin `src-tauri/`, so `server/` can reuse
the core at 0.5 without an extraction under pressure; `.notes/` restricted to
data that can be rebuilt, with the "delete it — did the user lose anything they
wrote?" test that keeps it from silently becoming the proprietary store ADR-001
forbids; sync deferred but its identity model protected, because an app built on
path + `modified_at` cannot be given sync later, only rewritten; Git dropped as
a dependency; no network port opened by default, since an editor that quietly
listens on a laptop joining untrusted networks is not a default worth shipping;
and desktop before mobile, with the filesystem seam carried from 0.1 so that 0.4
is an adapter rather than a rewrite.

ADR-006 is the one that records a reversal: the project was first sketched as a
Markdown editor with a public Git repository attached, and local-first replaced
it. Written down as a decision rather than dropped, so the idea does not come
back as a suggestion.

Also fixes a section reference in `roadmap.md` that pointed at
`architecture.md#3` when the filesystem abstraction is §4 — stale in the same
pass that created it.

## 0.3.0 - an item leaves the queue only when it has been built

`0.2.1` put the deleted drafts back. This writes down the rule that would have
stopped them being deleted, because an override nobody wrote down is not an
override — it is a mistake waiting to be repeated by whoever reads the rules and
obeys them.

**[ADR-009](docs/decisions.md#adr-009--an-item-leaves-continue-only-when-it-has-been-built):
an item leaves `.continue/` when the thing it describes has been BUILT** — not
when it has been documented, decided, translated or written up. A queue note
reading "a black screen with a yellow ball in the middle" stays in the queue
until that screen exists and works. **Size is never a reason to move an item
out**, which is the second half of the override: the fleet rule sending a
half-page queue item to `docs/` is exactly the rule that was followed into the
`0.2.0` mistake, and a 1 300-line specification stays in the queue while its code
does not exist. And nothing leaves the queue before it has been committed — the
operational half, which would have made `0.2.0` cost a `git revert` instead of a
reconstruction from memory.

The ambiguity that caused it is one word, and the ADR names it: the fleet
convention says a document moves to the record when it describes "something that
already exists", and *exists* was read as the definition existing rather than the
thing existing. Under the first reading, describing something well is what makes
it real. The failure is worst on a new project and that is not incidental — on
day one everything is words and nothing is code, so a rule that retires an item
once its text is tidy retires the whole queue. Which it did: four open items to
zero, with no application code written.

Golden rules 1 and 2 in `CLAUDE.md`/`AGENTS.md`, the "how it works" list in
`.continue/README.md` and the "where a new document goes" table in
`docs/README.md` all said the old thing and now say this one, each pointing at
ADR-009. Three files repeating a rule is worse than one when they disagree, and
they disagreed with the owner's intent in the same direction, which is how the
mistake looked correct at every checkpoint.

This is a `Y` because an ADR that overrides a fleet convention now counts as one.
That trigger did not exist before this commit and is added by it — a repository
quietly diverging from the fleet is exactly the change that has to be visible in
the version history, and `Z` would have buried it.

## 0.3.0 - write the queue in Portuguese and translate on the way out

[ADR-010](docs/decisions.md#adr-010--continue-is-written-in-portuguese-everything-else-is-english):
`.continue/` is written in Portuguese, and translation to English happens at the
moment the material leaves the queue — which, per ADR-009, is the moment the
thing has been built. Everything else is unchanged and stays English (US):
`docs/`, commit messages, pull requests, issues, code comments, changelog
entries, release notes.

The queue is where the owner thinks before anything exists, and a second language
is a tax on precisely the part of the work least able to carry one. It was also
part of the `0.2.0` argument for emptying the queue — "it is in Portuguese" read
as a defect to fix rather than as the queue working correctly.

**The exception is written outside the `LANGUAGE-RULE` markers, and that placement
is the point of the commit.** That block is a marked echo regenerated from
repodocs; an exception written between the markers is erased by the next fleet
pass with nobody noticing, leaving a repository whose stated rule contradicts its
practice. The precedent is `BLUE3-INTRANET`, whose language exception sits
outside the block for the same reason. The new section says so in its own first
line, so that a later reader tidying the file does not move it inside.

`.continue/README.md` stays in English and now says why: it is the folder's
index, not queue material.

## 0.9.2 - the acceptance document says the matrix is green, because now it is

`ACCEPTANCE-0.1b.md` was written while CI was still red and said so: *"no CI run
exists for this milestone yet"*. The `0.9.1` fix made the matrix green on all
four platforms, which made that line wrong an hour after it was written. It now
says what happened, including that the Linux leg had been red since `0.7.5` —
scope §19's *"sem verde nos quatro, marco desktop não fecha"* is satisfied by
that run, not by a document claiming it.

## 0.9.1 - the ENOSPC test needed the one privilege the runner has

CI had been red on the Linux leg since `0.7.5`, and on that leg alone: Windows,
macOS, Arch, the contracts job, the frontend and the crash loop were green
throughout. The failing step was the full-disk test, with
`unshare: write failed /proc/self/uid_map: Operation not permitted`.

**It is the case the script already anticipated, arriving from the machine
nobody expected it from.** Ubuntu 24.04 ships
`kernel.apparmor_restrict_unprivileged_userns=1`, so a GitHub runner cannot
create the user namespace the test mounts its `tmpfs` in — and it is also the
one machine in this project with passwordless `sudo`. `tools/enospc.sh` now
tries both, in the order that needs the fewest privileges: the namespace first,
because that is what a developer runs and it leaves nothing mounted anywhere,
then `sudo -n mount -t tmpfs`. `sudo -n` never prompts, so a machine with a
password falls through rather than stopping the gate to ask for one.

**And a skip is now a failure where it matters.** `NOTES_REQUIRE_ENOSPC=1` is
set on the CI leg: a runner that lost both mechanisms would otherwise skip in
silence, which is precisely the failure mode D-01 was written to refuse two
versions ago — a check that quietly opts out is not a check.

**The lesson is mine and it is worth writing down.** Six commits went out
without the CI result being read, on the assumption that a green local gate
meant a green matrix. It did not, for a reason the local gate structurally
cannot see: the developer machine allows the thing the runner forbids. The
matrix exists for exactly that, and it is only useful if somebody looks at it.

## 0.9.0 - milestone 0.1b ships: search in the file, the acceptance document, and five ADRs

The last scope item and the record. `@codemirror/search` gives `Ctrl+F` and
`Ctrl+H` **on the buffer in front of the user** — which is why it searches what
is being typed rather than what is saved. Global search is 0.1c and is a
different thing entirely: it scans the workspace in the core, streams results
and is cancellable.

[docs/ACCEPTANCE-0.1b.md](docs/ACCEPTANCE-0.1b.md) puts each of scope §17's five
criteria against a named test or a documented manual step, and says plainly
where a criterion is met **in the core** and unobserved in the window. All five
are met; criterion 1 is qualified, because nobody has watched a tab update.

**262 Rust tests and 8 `vitest` cases.** The `fixtures/xss/` census renders every
payload under all four combinations of `raw_html` and `remote_images`, so adding
one is enough and forgetting to write a test for it cannot make it pass.

**What the preview IR costs, measured rather than argued.** Turning `Rendered`
into JSON is 6–9% of render-plus-serialise at any size a person writes and 18%
at the 5 MiB edge case: not where the time goes, and nothing was engineered
around it. What the profile *did* say is that the cost tracks element count
rather than bytes — 1 MiB of dense HTML costs about what 5 MiB of prose does —
and that is written down so the next person measures the right thing.

Five ADRs, for the decisions that outlived the milestone that made them:
**ADR-025** golden corpus, and why blessing is not accepting; **ADR-026**
reconciliation driven from what vanished, and a full scan that announces no
creations, amending ADR-014; **ADR-027** not being able to watch is a state of
the workspace rather than a failure; **ADR-028** a resolution keeps the version
it did not choose; **ADR-029** `mailto:` and every scheme but `http(s)` render
as text.

`docs/ARCHITECTURE.md` is `ACTIVE` for §§7–10 — they describe code that exists
now — and §17.1 gained four more rows where the implementation and the
Portuguese scope had to be reconciled out loud.

**What is not done, in one line: nobody has launched the window.** The
interface compiles, typechecks, bundles, and has tests over the one piece of it
that is logic rather than markup. Everything else about it is unobserved, and
`ACCEPTANCE-0.1b.md`'s *Not verified* section lists it item by item rather than
leaving it to be discovered.

## 0.8.5 - the watcher, reconciliation, and identity that survives an external rename

`ARCHITECTURE.md` §8 and §9 in code, and the last three 0.1b criteria that can
be asserted without a window.

**`stat`, then hash. Everything else is a hint.** A watcher event, a window
regaining focus, a tab switch and the 5 s poll all arrive at the same function
as *these paths may have moved, go and look*. Nothing believes an event; size
and mtime alone never conclude anything (scope §12), and reconciliation never
writes.

**The self-write filter is armed before the write, not after.** Otherwise there
is a window exactly as long as the write in which the application's own autosave
comes back as an external change. It is consumed on its first match and expires
after two seconds, so **someone else writing the same bytes right afterwards is
still seen** — there is a test named after that, because it is the half that is
easy to get wrong.

**Identity correlation is driven from what vanished.** §9 phrases it as
*"appeared := disk paths not in registry"*, which here is nearly every file —
the registry is lazy. Driving it from the vanished side computes the same answer
and costs nothing on every tick but one. Rule 1 is a unique native id, rule 2 a
unique non-empty hash — **a zero-byte file is never correlated**, because every
empty file has the same digest — and rule 3 is a new identity, because
re-identifying a note is cheaper than attaching one to the wrong history.

**Two design defects the tests found before the push.** A full scan reported
every note nobody had opened as `Created`, which on a real workspace means
announcing a thousand creations each time the window regains focus, and which
blew the hash budget with events that were not changes; `Created` is now a
hinted-path signal only (D-13). And the editor could not accept a reload at all:
the CodeMirror view is keyed on the note id, so replacing `doc.text` did nothing.
It now takes the new text in **one transaction** with the selection clamped and
kept — rebuilding the view would throw away the undo history and put the caret
at the top of a note the user was reading half-way down — and the transaction is
annotated so the update listener does not mark the buffer dirty and autosave
text the user never typed.

**Not being able to watch is a state of the workspace, not a failure.**
`watch()` returns a `Watch` with a `degraded` reason rather than an `Err`: a
network mount, a SAF tree and a kernel out of inotify watches all mean *poll
instead and say why*, and the inotify case says it with the `sysctl` that raises
the limit. The interface shows the reason and keeps working.

The hash budget is 50 files per tick with the rest queued, and a test asserts
the queue drains and that every change is reported **exactly once** — a budget
that silently dropped work would be worse than no budget.

`notify` 8.x, not the 9 release candidate, and the debouncer is ours (D-12).

## 0.8.4 - rename, move, duplicate and delete, and the identity that survives them

The four entry operations of 0.1b, and the criterion they exist to satisfy:
**a rename performed by the application never resets a tab.**
`ARCHITECTURE.md` §9 says a rename the app performs never enters identity
correlation — it updates the registry directly — and `Registry::repath` is that
sentence in code. Renaming a folder carries every note beneath it, because the
notes inside a folder someone renamed did not change and giving them new ids
would lose their history for a reason invisible to the person who did it. The
prefix test is on a path boundary, so `pasta2/` is not dragged along by a rename
of `pasta/` — a naive `starts_with` corrupts the registry silently, which is why
there is a test named after it.

**Duplicate never overwrites**, per scope §17: `create_new` throughout, a copy
gets an identity of its own because a new file is a new note, and the name is
`nome (copy).md` → `nome (copy 2).md`, in ASCII and the same in every language
(D-10). **Move refuses a collision and names what is in the way**, which is what
lets the interface ask rather than guess, and a folder cannot be moved inside
itself.

**Delete has a trash now**, and says which of the two things happened. `trash`
is a dependency from this commit; `caps.trash` decides whether to try, and a
failure — no bin on a removable stick, no session bus in a container — degrades
to a permanent delete with a *different sentence in the interface*, never a
silent one (scope §7.7, D-11). The notes leave the registry; **their drafts do
not**, because a note deleted while it held unsaved edits is precisely the case
where the draft is the only copy of them.

The tree grew a context menu for the four, and the frontend a `notice` channel
for a thing that went right — an error banner is the wrong shape for "moved to
the trash, so it can be put back".

**The Windows cross-check earned its place again.** `tools/check.sh` failed on a
`let mut f` that is only mutated inside a `#[cfg(unix)]` block: fine on Linux,
`-D warnings` on Windows, and invisible to every other step of the gate. That is
the third time this class of defect would otherwise have been found by CI, and
the first time it was found before the push.

## 0.8.3 - Source · Preview · Split, and the conflict screen 0.1a shipped without

The interface catches up with the core. `Ctrl+E` cycles Source → Preview →
Split, the mode is remembered per workspace in `session.json`, and the preview
renders through `markdown_render`.

**`innerHTML` is assigned in exactly one component, and the comment above it
says why.** The string came from `notes-markdown` behind `ammonia`; nothing else
in this application may assign it, and that component must never render a string
it did not get from that command. A click inside the preview never navigates: a
relative link opens the note in-app, an anchor scrolls, an `http(s)` link goes to
the operating system's browser through `shell_open`, which **checks the scheme
again in Rust** — the capability is what the WebView may ask for, and the check
is what the process will do. Blocked remote images are named in a banner with a
button that turns them on for this workspace, because a silent gap is worse than
a visible one.

**The comparison screen is the piece 0.1a left out.** The core suspended
autosave and wrote the draft; the interface said only that something had
happened. Scope §12's four resolutions are now all reachable — *comparar* as a
screen (`ARCHITECTURE.md` §17.1: it changes nothing on disk and reads two
strings the frontend already holds), and the other three as one call to
`conflict_resolve`. It reads the disk version with `note_reload`, which touches
no buffer, and shows the two side by side with the differing lines aligned.

**The diff is sixty lines of this repository's own**, for the reason
`notes-markdown` writes its own slugs: a dependency that changes how a diff
aligns changes what a user sees at the one moment they are deciding which
version of their work to keep. Common prefix and suffix are trimmed first, so a
one-line change in a 6 000-line note is cheap; past four million cells the
alignment is skipped and the differing middle is shown as one block, **loudly**,
because a window that stops responding at that moment is worse than a coarse
answer. Eight `vitest` cases hold it, and the one that matters asserts no line
from either version is ever lost. `npm test` joins the local gate and CI.

A mixed-EOL note now offers `note_convert_eol` in its read-only banner rather
than only explaining why it cannot be edited.

Two things were deliberately **not** done on the way past, and both are in
`docs/DECISIONS-0.1b.md`: the preview serves raster images only, because
"probably safe because of a browser rule" is not the same as safe by decision
(D-08); and `shell().open` stays deprecated rather than migrating to
`tauri-plugin-opener`, because that means a new dependency and a capability
edit, and scope §19 sends both to the owner (D-09, with the whole change written
out for whoever makes it).

## 0.8.2 - the three ways out of a conflict, each keeping the version it did not choose

Scope §12 lists four resolutions — *comparar · manter o meu · usar o do disco ·
salvar como `nome (local).md`* — and `ARCHITECTURE.md` §17.1 had already settled
that **compare is not one of them**: it changes nothing on disk and reads two
strings the frontend is already holding, so it is a screen rather than a
command. The other three are `conflict_resolve` now.

**The rule they share is the reason the module exists.** Resolving a conflict is
the one moment a user can lose a morning by answering a dialog quickly, so the
version they did not choose is written to `conflicts/` *before* anything else
happens: `KeepLocal` snapshots the disk and then overwrites it, `UseDisk`
snapshots the buffer and then throws it away, `SaveAsCopy` writes the buffer to
`nota (local).md` and leaves the note exactly as the other program wrote it —
numbered `nota (local 2).md` when that name is taken, because `create_new` never
overwrites and a second conflict has to have somewhere to go.

`KeepLocal` passes no `base_rev` to the write, deliberately: the user has just
been shown both versions and said which one wins, and re-checking the revision
there would refuse the very thing they answered.

**The removal case both ways.** A note deleted externally with a dirty buffer:
`KeepLocal` recreates it — the only circumstance in which this application
recreates a path it did not create, and only because the user asked — and
`UseDisk` accepts the deletion, keeps the buffer in `conflicts/` anyway, and
returns `NotFound` so the tab can close.

`note_convert_eol` arrives with them, and it is the one command in this
application that rewrites a file the user did not edit. It exists for one
situation: a mixed-EOL note opens read-only, and without a conversion the
application would be refusing to edit a file while offering no way forward. The
old bytes go to `conflicts/` first. It found a real trap on the way —
`TextProfile::detect` normalises `\r\n` only when the *whole* file is CRLF, so a
mixed file reaches the caller with its endings intact and the flattening has to
happen in the conversion itself.

`conflicts/` follows §4.3: `<NoteId>/<iso-ts>-<local|disk>.md` with a sidecar,
colons stripped from the timestamp because they are legal on ext4 and illegal on
NTFS. Resolved snapshots are pruned after `files.conflict_retention_days` (30,
`serde(default)` so an older `settings.json` still loads at schema 1), **`0`
means keep them** rather than delete them all, and the 200 MB warning says so
and deletes nothing — making room by throwing away the only copy of something a
user wrote is the failure the directory exists to prevent. An *unresolved*
conflict is a draft, and nothing prunes those.

`note_reload` and `note_close` land with them: reload re-reads from disk and
lets the caller decide when a buffer may be replaced, and close lifts the
suspension while **leaving the draft alone** — a draft outlives its tab.

## 0.8.1 - the preview IR crosses the IPC, and the measurement that says it may

`markdown_render`, `markdown_outline` and `markdown_trust_set` are commands
now, and `notes-asset://` is a registered scheme. That completes
`docs/ARCHITECTURE.md` §10 in code: **sanitized HTML crosses for the preview, a
slim `Document` crosses for the outline, and no AST crosses at all.**

**The asset scheme is a second entry point into the workspace, and it resolves
nothing itself.** The WebView has no filesystem capability, so a note that shows
a picture cannot reach for the file; the preview writes
`notes-asset://<workspace-id>/<relative/path.png>` and the handler in
`src-tauri/src/asset.rs` hands the path to `notes-core`, which applies the same
root jail as every command — the string check, then `notes-fs` re-resolving each
segment and refusing a symlink. `tests/preview.rs` proves that with a symlink out
of the root and asserts the file it pointed at is untouched. Only raster image
types come back; a `.txt` and a `.md` are both `Unsupported`, so the preview
cannot be used to read one note into another. Responses carry
`default-src 'none'; sandbox` and `nosniff`, and a failure has an empty body —
a message would say whether a path exists outside the root, and that is not a
question the preview is entitled to ask.

**Raw HTML and remote images are per workspace**, in the registry rather than in
the global settings: trusting the notes in one folder says nothing about
another, and the setting survives a restart because that is the only reason to
persist it at all.

**The serialisation cost was measured, not guessed** — `cargo test -p notes-core
--test cost -- --ignored --nocapture`. Turning `Rendered` into JSON is **6–8%**
of render-plus-serialise for anything of a size a person writes, and 18% for the
5 MiB edge case; it is not where the time goes, and nothing was optimised for
it. What the profile did show is that `ammonia`'s builder was being assembled
per render: 0.385 ms → 0.293 ms for a 337-byte note once it is built once. That
is a small number and it is stated small, because the point of measuring first
is being able to say which numbers are real.

## 0.8.0 - notes-markdown reads the two fixture corpora it was written against

`fixtures/xss/` was committed at 0.1a with a README calling each file *"an
assertion, not a sample"*, and nothing read it. This commit is the thing that
reads it, and the corpus it needed beside it.

**The fixtures came first, and that mattered.** `fixtures/markdown/` holds
seventeen inputs, each with the exact HTML and the exact `Document` it must
produce, compared byte for byte; `fixtures/markdown/README.md` states the
contract one row per file *before* any of it existed. The goldens are generated
with `NOTES_BLESS=1` and then **read against that table** — blessing is not
accepting (docs/DECISIONS-0.1b.md D-04). That reading caught four defects the
suite would otherwise have frozen as decisions: `outra.md#uma-secao` lost its
fragment; `<alguem@example.com>` was classified as a relative path and rendered
as a note link to a file with an `@` in its name; a refused image dropped its
alt text; and a bare `https://…` in prose was not linkified, which scope §8.1
lists among the GFM features. All four are fixed and pinned.

**The XSS corpus is now a census.** Every `.md` in `fixtures/xss/` is rendered
under all four combinations of `raw_html` and `remote_images` and checked
structurally — tags and attributes read back out of the sanitized output, never
substrings. `safe-in-code.md` is why: it must render `javascript:alert(1)` **as
text**, so a suite that greps for `javascript:` asserts the opposite of the
requirement. Adding a payload to the folder is therefore enough; forgetting to
write a test for it cannot make it pass. Each file also keeps a named test of
its own, asserting it was refused for the right reason and that the rest of the
note still rendered.

**Two layers, on purpose.** The rewrite pass in `url.rs` decides what every
destination may become — schemes, root escapes, the raster-only `data:`
allowlist that excludes `image/svg+xml`, remote images blocked and named rather
than silently missing. `ammonia` then applies a closed allowlist that knows
nothing about notes, forces every `<input>` to be a disabled checkbox, and
permits exactly three `style` values, on table cells only. A mistake in one has
to coincide with a hole in the other to reach a user.

**`mailto:` renders as text**, and so does an email autolink. Scope §8.4 says
*"outros esquemas recusados"*, and `shell:allow-open` is restricted to `http`
and `https` — a `mailto:` anchor would be a link that does nothing when clicked.
Widening that capability is the owner's act, not the renderer's (D-06).

**One 0.1a defect surfaced on the way and is fixed here.** `RelPath::root()`
serialises to `""` and `TryFrom<String>` refused `""`, so the type could not
deserialise a value it produces. `tree_list` takes a `RelPath`, and the
frontend's `ROOT` is that string: every listing of the workspace root was
rejected by argument deserialisation before the command body ran — the sidebar's
first call on every launch. `parse` still refuses an empty name; only the wire
form accepts it (D-05). Three tests hold the line.

`docs/ARCHITECTURE.md` §10 is rewritten to describe what was built rather than
what was proposed. The generated-types check now covers `notes-markdown` and asks
two questions instead of one — `git diff` for a changed file and
`git ls-files --others` for an untracked one — because a type introduced by a
new crate arrives untracked, which is how eight new `.ts` files stayed invisible
to a green gate.

## 0.7.5 - the debt 0.1a left: the Windows check runs by default and the full disk is automated

Three things 0.1a left behind, cleared before any 0.1b feature so that the
milestone starts from a gate that is actually closed.

**The full-disk criterion is automated, and it is the one that mattered.**
[ACCEPTANCE-0.1a.md](docs/ACCEPTANCE-0.1a.md) §5 read *partly met*: `IoKind`
classified errno 28 in a unit test, but nothing exercised the path from a
filesystem that is really out of room to a visible error and a recoverable
buffer — the two steps in that gap being `write_atomic` returning `Err` at the
right moment and `settle` writing the draft instead of propagating. The document
called automating it "a decision about CI privileges", because the manual recipe
wanted `sudo mount -o loop`. It does not need one: an **unprivileged user
namespace** can mount a `tmpfs`, and a size-capped `tmpfs` over its limit returns
ENOSPC exactly as a full disk does. `tools/enospc.sh` builds that namespace and
runs `notes-core`'s `tests/enospc.rs` inside it, in the local gate and on the
Linux leg of CI, with no privileges at all and no mount left behind anywhere.
The test asserts the whole path: `WriteFailed { kind: DiskFull }` rather than an
`Err`, the note byte-identical afterwards, no `.tmp` left in the user's folder,
the draft holding the buffer verbatim, and reopening the note offering it back.
Criterion 5 is now **met**; the reasoning and the loopback alternative it
displaced are [DECISIONS-0.1b.md](docs/DECISIONS-0.1b.md) D-03.

**The Windows cross-check runs by default.** `tools/check.sh` gained it at
`0.7.3` and then skipped it whenever `x86_64-pc-windows-gnu` was not installed —
so the one check that would have caught both Windows compile failures was
missing on exactly the machines that had never added the target. It now installs
the target once and runs. `NOTES_NO_WINDOWS_CHECK=1` opts out deliberately; a
machine with no `rustup` gets a loud warning rather than a failed gate, because
refusing to run the test suite over a cross-compilation concern trades a real
check for a hypothetical one (D-01).

**And the queue index points at a file that exists.** `.continue/README.md`
linked `ARCHITECTURE.md` at the repository root, where it has never lived. That
is a pointer, not queue material — the README says of itself that it is the
folder's index — so repairing it is not the tidying the queue rule forbids
(D-02).

`docs/DECISIONS-0.1b.md` opens with these three, in the same shape the 0.1a log
uses: what was decided, which gap it closed, and what to do instead if the owner
disagrees.

One stale transcript went with them: `ACCEPTANCE-0.1a.md` §3 still quoted 22
edge-case files saved unchanged, from before D-20 and D-23 removed the names no
target filesystem could hold. The corpus is 21 files — 17 saved unchanged, 4
read-only — and 227 in total across both corpora.

## 0.7.4 - the CI matrix is green on all four platforms

Ubuntu, macOS, Windows and Arch, plus the contracts job, the frontend and the
1000-round crash loop. `docs/ACCEPTANCE-0.1a.md` said the matrix had not run;
now it has, and what it found is written down there as a table.

**Not one of the four rounds was a failing test.** Every problem stopped the
build or the checkout before a test could execute — an unclonable repository on
Windows, a corpus APFS cannot materialise, two compile failures behind `cfg`
walls Linux cannot see. That is the argument for the matrix in one line, and it
is why "it passes here" was never the same claim as "it passes".

What remains asserted rather than observed is narrower now: the suite runs on
ext4, APFS and NTFS, so §11's rows for SMB, NFS, exFAT and FUSE are the ones
still unproven.

## 0.7.3 - check the Windows target locally instead of discovering it in CI

The third CI round failed on Windows for the third time in a row, and for a
class of reason Linux cannot see: a helper used only under `#[cfg(unix)]` is
**dead code** on Windows, and `-D warnings` makes that a build failure. Not a
test failing — the crate does not compile, so nothing runs. Three symbols were in
that state (`IoKind`, `drafts_dir`, and two symlink tests that kept a fixture
they no longer used), each behind a `#[cfg(unix)]` block inside an otherwise
portable function.

They are fixed by making the whole test Unix-only where that is what it is,
rather than by threading `cfg` through a function body — which is also more
honest: `no_command_accepts_a_path_outside_the_root` was two tests, a string
half that needs no disk and a symlink half that does, and splitting them says so.

**`tools/check.sh` now runs the gate including
`cargo clippy --target x86_64-pc-windows-gnu`.** It costs one `rustup target
add`, type-checks without linking, and would have caught all three of these plus
the unstable-API failure at `0.7.2` — about thirty minutes of CI, found in
seconds. The step skips with a message when the target is absent rather than
failing.

123 tests; native and Windows targets both clean.

## 0.7.2 - the second CI run found two more, and both were the product

The first pass fixed the harness. This one is code and corpus.

**Windows did not fail a test — it failed to compile.**
`MetadataExt::volume_serial_number` and `file_index` sit behind the unstable
`windows_by_handle` feature, so `native_id` could never have built on stable.
It now returns `None` there and `Caps::LOCAL.native_id` is `cfg!(unix)`, which is
the degradation `ARCHITECTURE.md` §11 already specifies: correlation falls back
to the content hash and yields a new `NoteId` in more ambiguous cases — the safe
direction, and it costs nothing at 0.1a because nothing correlates yet. Doing it
properly needs `GetFileInformationByHandle` and belongs with its first consumer
at 0.1b.

**macOS found the general form of the trailing-dot defect.** Two more sets of
names cannot be materialised on APFS: `Duplicate.md` and `duplicate.md` are *one
file* on a case-insensitive filesystem, so git checks one out over the other and
the survivor reports as modified on a clean clone; and APFS normalises to NFD, so
the NFC name in the index and the NFD name on disk disagree, leaving one missing
and one untracked. Both pairs are gone from the committed corpus and are created
at runtime by tests that **ask the filesystem what it does** rather than assume —
the case test asserts a collision only where the root folds case.

The rule generalises, and is written down: a committed fixture must be
materialisable on every platform in the matrix. What tests a thing a filesystem
cannot represent is built at runtime.

That is three defects in two runs that only a real matrix could find, and two of
them made the repository unusable on a platform before a single test executed.
122 tests; `fmt`, `clippy -D warnings`, the workspace suite and the generated
types are all clean here.

## 0.7.1 - the CI matrix ran for the first time and found four real problems

Three were the test harness. **One made the repository unclonable on Windows.**

`actions/checkout` did not fail a test — it aborted:
`error: invalid path 'fixtures/edge-cases/trailing-dot.md.'`. A file whose name
ends in a dot cannot exist on NTFS, so git refuses the entire checkout. Every
Windows contributor's first command would have failed, and **no test could have
caught it, because no test ran.** The file is gone from the committed corpus; the
rule it covered is a unit test, and the "an existing odd name is listed, never
renamed" half is created at runtime by a test that skips on Windows.

That defect exposed a gap: scope §7.6 requires a **new** name to follow a
portable rule and nothing implemented it. `portable_name` now refuses
`\ / : * ? " < > |`, control characters, a trailing dot or space, and the Windows
device names — checked against what the user typed **before** `.md` is appended,
because otherwise `trailing-dot.` becomes `trailing-dot..md`: legal, and not what
they asked for. A name already on disk is still never touched.

The other three, each recorded with its alternative:

- **Arch** runs its container as root, and root ignores permission bits, so the
  denial the write-failure test needs could not be arranged and it observed a
  successful write. It now skips as root and says so. Asserting anyway would have
  made it pass for the wrong reason everywhere else and mean nothing there.
- **macOS** resolves `/var` to `/private/var`, so a temp directory has two names
  and the registry stores the resolved one; the test was comparing the name it
  handed in.
- **contracts** ran `cargo test --workspace`, which builds the Tauri application
  and needs GTK, WebKit and glib — on a job whose entire point is that it needs
  none of them. It now builds only the two crates that export types.

Ubuntu, the frontend and the 1000-round crash loop were green on the first run.

## 0.7.0 - milestone 0.1a ships: ARCHITECTURE.md is ACTIVE and its decisions are ADRs

A workspace is a folder, its `.md` files are notes, and editing one is safe
against everything else on the machine that might touch it at the same time.

**Seven of the eight acceptance criteria are met, one is partly met, and
`docs/ACCEPTANCE-0.1a.md` says which is which** — each against a named test or a
documented manual step, with the measurements rather than assurances:

- a 10 000-note, 197 MiB workspace **opens in 226 µs and its whole tree lists in
  37.5 ms**, two orders of magnitude under the one-second criterion, with the
  registry still empty afterwards — proof that listing assigned no identity and
  therefore hashed nothing;
- **1000 kills mid-save, 0 failures**, no truncated or empty note;
- **228 files opened and saved unchanged with `git status` clean**, in the
  criterion's literal form, plus a hermetic copy-based version that cannot dirty
  the repository;
- the external-append case, the path-escape cases and "opening a folder creates
  nothing" are all automated in the core, as the criteria require.

**The one that is only partly met is said so plainly.** Permission-denied is
automated and proven to leave a recoverable draft; **no test fills a
filesystem**, so the path from a real ENOSPC to a visible error is documented as
a manual step and listed as unverified. Automating it needs loopback privileges
in CI, which is a decision about CI rather than about this milestone.

`ARCHITECTURE.md` becomes `ACTIVE`, and the twelve decisions it introduced become
**ADR-013 … ADR-024**. Three are worth naming here. ADR-014 amends ADR-005 once
rather than twice, closing both readings of its Decision together: identity never
enters a note file, and the content hash is correlation rather than identity —
which is what keeps the promise that the app never writes what the user did not
type alive through 0.6, the milestone at which most note applications break it.
ADR-020 records that one command per operation was chosen over a single
`dispatch` on a capability argument, not a stylistic one: permitting `dispatch`
permits `delete`, and there is no way to grant half of it. ADR-021 records why
autosave and the base-rev guard could not ship apart — the moment autosave
exists, the app is writing to files that VS Code or an agent may be writing too,
and without the guard it overwrites them.

`docs/DECISIONS-0.1a.md` holds the nineteen calls the specification did not make,
each with the alternative if the owner disagrees. Two changed the design rather
than filling a hole: the case-sensitivity probe reads instead of writing, because
the mechanism specified would have created a file inside a folder that was merely
opened; and the temporary file has a deterministic name, because the crash loop
proved that random ones accumulate in the user's folder forever.

**Not verified, and not claimed: the window has never been launched.** Everything
above comes from the core and the corpus. The CI matrix — Ubuntu, macOS, Windows
and an Arch container against rolling `webkit2gtk-4.1` — has not run yet either,
so `ARCHITECTURE.md` §11's capability matrix remains a specification rather than
an observation. Milestone 0.0 stays open in `.continue/`, on hardware this
machine does not have.

A `Y` bump: a completed roadmap milestone.

## 0.6.1 - the Tauri shell, the typed IPC boundary, and the 0.1a interface

Nineteen commands, one per operation, each of them parse → call the core →
return. `src-tauri` holds no policy: a single `dispatch` command was rejected in
`ARCHITECTURE.md` §18.8 because Tauri's capabilities are per command, so
permitting `dispatch` would permit everything.

**The generated TypeScript found a real defect.** `mtime_ns` is around
1.7 × 10¹⁸ and `Number.MAX_SAFE_INTEGER` is 9.0 × 10¹⁵, so a nanosecond
timestamp sent as a JSON number is rounded by JavaScript — and it does not
merely display wrong. `BaseRev` travels back to the core on every save, so a
rounded timestamp would make the cheap check disagree with the disk on every
write and quietly send each one down the hashing path. It now crosses as a
string, with a test that asserts the exact round-trip above the safe integer.
No test that stayed inside Rust could have caught it.

The capability file grants `core:default`, `dialog:allow-open`, clipboard read
and write, and `shell:allow-open` restricted to `http(s)`. **No `fs:` permission
exists in it**, and CI greps for one — the check `ARCHITECTURE.md` §12 asked for
in as many words. A second job deletes `ipc/generated`, regenerates it and fails
on any diff, because Rust and TypeScript disagreeing about the wire while both
compile is the failure the generator exists to prevent. A third fails when the
two i18n catalogues do not carry the same keys, since a missing key is a blank
label in exactly one language.

The interface is the 0.1a list and nothing beyond it: welcome with recents,
lazy tree, CodeMirror 6, autosave with the base-rev guard, `Ctrl+S` as a flush
rather than the only path to disk, a draft banner, a conflict banner, and the
status bar carrying the seven states of scope §9 — each with a word and a glyph
as well as a colour, and `saved` set only from a `SaveResult`.

The store holds the stale-save guard: a save paints the tab clean only when the
`buffer_version` it returns still equals the current one, so an old save landing
after new keystrokes cannot mark the buffer saved. While a note is in conflict
the debounce writes to the **draft** instead of the note, which is the rule §5
states and which needs the command D-11 added.

The 1000-round crash loop passed here: no truncated or empty note, and temporary
files never exceeded one.

`cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test
--workspace` and `npm run build` are all clean, and the CI matrix now runs them
on Ubuntu, macOS, Windows and an Arch container against rolling `webkit2gtk-4.1`.

## 0.6.0 - notes-core: the write protocol, drafts, the registry and the lock

117 tests, none of which needs Tauri or a window. Four of the eight 0.1a
acceptance criteria are now automated tests rather than intentions.

**The write protocol** is `ARCHITECTURE.md` §5 with `base_rev` explicit on the
wire. The order matters and is asserted: identical content is a no-op that never
moves mtime, so an unchanged save leaves `git status` clean; a disk whose bytes
already equal the buffer is *convergence*, not a conflict; a change in mtime with
an unchanged hash is a touch, and only a changed hash is a conflict. Size and
mtime never authorise an overwrite on their own.

**A failed write is a result, not an error**, and that was a real bug found by
writing the acceptance test first: propagating `Err` out of `save_note` skipped
the draft, so "disco cheio / permissão negada → buffer recuperável ao reabrir"
would have been false while the code looked right. The test denies write
permission on the directory and asserts the draft holds the buffer verbatim.

**`tools/crash-save-loop.sh` found a defect on its first run.** The note never
truncated across sixty kills — but every `SIGKILL` between the write and the
rename left a temporary file behind, and with a random suffix **they accumulate
in the user's folder forever**. No process cleans up after being killed, so the
fix is not cleanup: the temporary name is now deterministic, one per note, and
the next save overwrites it. The loop asserts that bound rather than asserting
zero, because zero is not achievable and a test that demands it would be
disabled within a week.

Seven more decisions in `docs/DECISIONS-0.1a.md`, each with its alternative. The
load-bearing ones: the registry is populated when a note is **opened** and never
by listing, because a `hash` per record plus population-on-listing would mean
reading every file in a workspace the criterion says must list in under a second;
`write_draft` exists as a command at all, because §4.2 wants a draft after 30 s
of dirty buffer and on exit while §5 gives the buffer to the frontend, so all
three rules were unimplementable; and `workspaces.json` gains `last_workspace`,
because picking the maximum `last_opened` is a tie-break invented at read time
that is wrong the moment two workspaces open in the same second.

State loading reads the `schema` before the body, so a file written by a newer
build is detected even when its shape no longer parses — that workspace opens
read-only and **nothing is overwritten**, with a test that asserts the bytes
survive.

A `Y` bump: a new crate.

## 0.5.0 - notes-model and notes-fs, with the root jail and the atomic write

Two crates, 76 tests, no Tauri anywhere near them.

**`notes-model`** is types and nothing else — the rule that makes the write
protocol testable against a fake filesystem later. `RelPath` refuses every escape
shape as a string and **never normalises**, because a normalised path is a string
that does not open the file the user has on any filesystem storing NFD;
comparison is `CompareKey`'s job, and it is a separate type so the two can never
be confused. `ContentHash` serialises as `b3:<hex>` — prefixed by the algorithm,
so changing hash one day is a migration rather than an ambiguity — and carries
the digest of the empty input as a constant, which `notes-fs` asserts against the
real hasher so the constant cannot rot.

`TextProfile` is where the byte policy lives, and where front-matter preservation
actually comes from: the editor only ever sees `\n` with no BOM, and `encode`
puts the file's own shape back, so YAML survives 0.1a because nothing rewrites
the buffer — not because a parser restores it. Mixed endings and invalid UTF-8
return a read-only reason instead of a lossy decode.

**`notes-fs`** is the seam. The root jail is two halves that fail differently:
`RelPath` refuses what can be seen in the string, and `LocalFs::resolve`
`symlink_metadata`s each segment as it appends it, because a symlink is a
perfectly well-formed relative path that resolves somewhere else. Both halves run
on **every** call — a root validated at open time says nothing about the path
being used now.

The atomic write is temp, fsync, mode copy, re-stat, rename, `fsync` on the
directory — the last one because without it the contents survive a power cut and
the name may not. `expect` re-stats immediately before the rename and returns
`Diverged` with **nothing written**; a test asserts the external content is still
there afterwards. A rewrite with identical bytes moves mtime and not the hash,
and the test for that is the one that keeps size-and-mtime from ever authorising
an overwrite on its own.

The case-sensitivity probe reads instead of writing (D-01): it flips the case of
one character of an existing name and compares `dev`+`ino`. Inconclusive resolves
to *insensitive*, and the asymmetry is the point — a missed fold refuses a
legitimate name, the opposite lets a create pass its collision check and
overwrite a note.

Five decisions the specification left open are in `docs/DECISIONS-0.1a.md` with
their alternatives: a typed `IoKind` so a full disk is distinguishable from a
denied permission by *code* rather than by a string the contract says not to read;
`watch()` answering `Unsupported` until 0.1b rather than pulling `notify` early;
a fixed table of byte shapes instead of a property-testing dependency; NFC and
case-folding implemented in-crate rather than widening the four-dependency list
`ARCHITECTURE.md` §2 fixes for `notes-model`; and `delete` reporting `Permanent`,
which scope §7.7 allows as long as the user is told, and which no 0.1a command
can reach.

A `Y` bump: adding a crate is one, per `docs/versioning.md`.

## 0.4.1 - build the fixture corpora, because no fixture means no test

Milestone 0.1a's acceptance criteria are almost all statements about a corpus:
list `fixtures/basic` and `fixtures/large` in under a second, kill the process
during a thousand saves against `large`, open and re-save every file in `basic`
and `edge-cases` and see a clean `git status`. None of those corpora existed.

`fixtures/basic/` — 200 notes over a nine-directory tree, plus the files that
must **not** appear in it: a `.txt`, a `.png`, a dot-file, and three ignored
directories. `fixtures/edge-cases/` — 26 files, one per hazard the byte policy
has to survive: LF, CRLF, CR-only, missing final newline, BOM with each ending,
mixed EOL, empty, whitespace-only, invalid UTF-8, a lone surrogate, valid and
malformed front matter, front matter that is not on the first line, tabs, a name
with a space, a trailing dot, a case collision, NFC and NFD names, and 5 MB.
`fixtures/xss/` — 18 files, each an assertion rather than a sample, with two that
must **survive**: the payloads inside a code fence have to render as text, and a
renderer that strips them there is rewriting what the user wrote.

Both committed corpora come from `tools/gen-fixtures.py`, which is deterministic
by construction — a blake2b stream keyed on the file's own path, never
`random` — so regenerating on a clean checkout leaves `git status` empty and a
review can see where each byte came from. `tools/gen-large.sh` generates the
performance corpus at 10 000 notes and 197 MiB and is never committed.

**`.gitattributes` marks the corpus `-text`, and without it the byte-preservation
criterion would be theatre.** The files under test deliberately carry CRLF,
CR-only and mixed endings; git's default `text=auto` would normalise them on
commit and re-expand on checkout, handing the Windows runner different bytes from
the ones committed — so the test would pass or fail on git's behaviour rather
than the application's, exactly where it is most likely to break.

Two things the corpus cannot contain, recorded in `docs/DECISIONS-0.1a.md` rather
than discovered later: a nested `.git/` directory, which git will not track, so
that entry of the ignore list is covered by a unit test over a temp directory;
and, on Windows, the trailing-dot filename, which the generator skips with a
warning instead of failing.

`tools/crash-save-loop` is not here: it drives the write path, and the crate that
owns the write path arrives in the next commit.

## 0.4.0 - move the architecture into docs/ and resolve the scope contradictions

Milestone 0.1a starts here. Nothing prescriptive is left at the repository root:
`ARCHITECTURE.md` moves to `docs/ARCHITECTURE.md`, and the scope-v1 page it
replaced becomes `docs/architecture-v1.md` — which also removes the hazard of two
files whose names differ only in case, on a filesystem where §11 of the same
document says case may not distinguish them.

The eight contradictions the review found are resolved in the document itself:

**The scope wins on the write contract.** `note_save(note_id, text,
buffer_version, base_rev)` — the `BaseRev` is explicit on the wire rather than
held core-side. That is scope §9 as written, and it collapses the app and
`notes-mcp` onto one write path: the agent already had to send the base it read,
and a core-held `open_rev` would have given the app a second, weaker rule for the
same guard.

**The document wins on three**, all recorded in a new §17.1 rather than by
editing the queue: `notes-markdown` is 0.1b because its first consumer is the
0.1b preview and front matter survives 0.1a through the byte policy, not a
parser; conflict resolution has three variants because "compare" changes nothing
on disk and is therefore UI, not a command; and a draft is written on four
occasions rather than two, a superset that cannot weaken the guarantee.

**The default ignore list is a constant in `notes-core`**, not configuration. It
could not live in `.notes/config.json`: that file is off by default, and a
default that only exists once the user opts in is not a default. `.notes/`
extends the list and can never replace it — no configuration file can unhide
`.git/`.

**The dmabuf workaround is unconditional at 0.0** and gated by a setting only
from 0.1a, because `settings.json` is itself 0.1a: gating 0.0 on it would gate it
on a file that does not exist. From 0.1a a missing settings file degrades to
`auto`, never to `off` — not applying it yields a black window, applying it
needlessly yields slightly slower compositing.

**Case sensitivity is probed rather than assumed**, and the probe reads instead
of writing — see `docs/DECISIONS-0.1a.md` D-01. The mechanism the owner specified
would have created a temporary file inside a folder that was merely opened,
which scope §2.3 forbids and a 0.1a acceptance criterion tests for. The intent is
kept: nothing is assumed from the operating system, and the flag self-corrects in
both directions.

**npm, not pnpm** — the lockfile has been committed since `0.3.7`.

`§18` is corrected for the ADR pass that closes 0.1a: items 2 and 9 fold into one
ADR so that ADR-005 is amended once rather than twice in the same commit; item 3
drops its `index.db` half, which is already ADR-012; and item 11 splits, because
the WebKitGTK workaround and Arch-as-a-release-target are two subjects.

`fixtures/large/` joins `.gitignore` under ADR-011's test. `.continue/` is
untouched, as instructed — which leaves one stale link in its README pointing at
the old root path.

## 0.3.11 - record what the 0.0 spike established, and what it did not

`docs/SPIKE-0.0.md`, in two halves, because the second is the one that matters.

**Verified here**, on Debian 13 / X11 / no NVIDIA: `cargo build`, `cargo clippy
--all-targets` and `npm run build` with zero warnings, and 12 tests passing with
no Tauri and no window. The document says what those tests actually cover rather
than reporting a count.

**Not verified here, and not claimed.** The window was never launched on this
machine, so "renders correctly" is unverified even for Debian/X11 — the document
says so and gives the command. Wayland, NVIDIA, macOS, Windows, iOS and Android
do not exist here at all. The checklist for them is written to be *seen* rather
than reasoned about: the diagnostics panel prints the word `APPLIED`, so
criterion 1 is read off a screen, not inferred from the fact that the code looks
right.

**Milestone 0.0 stays open and its queue item stays in `.continue/`.** The tests
prove the decision, not the rendering, and the whole reason a spike exists is the
part that only hardware can answer. Closing it here would be the failure the
document exists to prevent: a milestone marked done because the machine that
could not test it had nothing left to run.

The queue also records that my `.continue/ARCHITECTURE.md` is superseded by the
owner's `ARCHITECTURE.md`. It is kept rather than deleted — it is where the
questions were asked, and three of the four were answered by the document that
replaced it.

## 0.3.10 - track ARCHITECTURE.md and retire the v1-derived page it replaces

`ARCHITECTURE.md` at the repository root, written by the owner and aligned to
`.continue/SCOPE_final.md` v2.0. It closes every item SCOPE §20 delegates —
layout, crates, core types, app-data schemas, the command contract, `CoreError`,
the inter-process lock, the markdown IR, `Caps`, distribution — and its §18 lists
the decisions to record as ADRs. It is `PROPOSED` and becomes `ACTIVE` in the
commit that ships 0.1a, which is when those ADRs get written and numbered from
the last one here.

It arrived untracked. Committing it is the same rule that `0.2.0` broke in the
other direction: a document the project is about to be built from, existing only
in one working tree, is one accident from being the loss this repository has
already paid for once.

**Two architecture documents was the actual risk**, and this closes it.
`docs/architecture.md` — derived from the **v1** draft — is marked `SUPERSEDED`
with a line telling the reader not to build against it, and it names the file
that replaces it. It contradicts v2 on identity and on the app-data layout, and a
stale document is worse than a missing one precisely because it has the authority
of being written down. It is kept rather than deleted: it is the record of what
was understood before v2, and its original status line is preserved underneath.

## 0.3.9 - track Cargo.lock, which the spike build produced and 0.3.7 missed

The workspace builds a binary application, so the lockfile is part of the source:
without it, a clone resolves whatever versions are current that day, and "it
builds here" stops being a statement about this repository. `0.3.7` reported the
build as passing and left the file that makes the result reproducible untracked.

## 0.3.8 - write the ADR the .gitignore was already pointing at

`0.3.3` added `target/`, `node_modules/`, `dist/` and `.vite/` to `.gitignore`
with a comment saying the exception is recorded as ADR-011. **ADR-011 did not
exist.** The rule in that file is that any exception beyond secrets needs an ADR
rather than a silent line, and a line that cites an ADR nobody wrote is a silent
line with a citation on it — worse than an uncommented one, because it reads as
settled.

ADR-011 states the test for admitting anything to that list: it is produced by a
command in this repository, from inputs in this repository, and reproducing it is
running that command. `src-tauri/gen/schemas/` passes and joins the list — it is
rewritten by `tauri-build` on every build and read only by an editor resolving a
`$schema` reference; `0.3.7` committed it by accident. `icon-source.png` fails
the test and stays versioned: it is what `tauri icon` consumes, and without it
the icons cannot be regenerated.

The ADR is numbered 011 and lands after 012, which was written first. The number
is an identifier, not a timeline, and `.gitignore` had already named this one.

## 0.3.7 - complete the 0.0 spike so it builds, tests and lints clean

The Rust half the previous commit said was missing: the Tauri crate, the
capability set, the window and CSP configuration, the icons, the five commands,
the stylesheet, and the platform module. `cargo build`, `cargo clippy
--all-targets` and `npm run build` all pass with zero warnings, and `cargo test`
runs **12 tests with no Tauri and no window**.

**The dmabuf decision was split into a pure function, and that is the point of
the commit.** 0.0's first acceptance criterion is that the Wayland + NVIDIA
workaround is applied automatically — on hardware this was not written on. A
function that reads the environment can only be checked by having the
environment. `decide_dmabuf(linux, opt_out, already_set, session, nvidia)` can be
checked by anyone: it applies on Wayland + NVIDIA, stays out of the way on
Wayland alone, on X11 with NVIDIA and off Linux, loses to
`NOTES_NO_DMABUF_WORKAROUND=1`, and never overrides a value the user set. Six
tests. **They prove the decision, not the rendering** — the window still has to
be looked at, which is why 0.0 stays open.

The other six cover the two things a spike can still get wrong in a way that
matters later: `..`, `sub/../../` and absolute paths are refused against the
resolved path rather than by string rules that each miss a case; and the atomic
write round-trips bytes exactly for empty, plain, CRLF, BOM-led and
accented/emoji payloads, leaving no temp file behind.

Three rules are honoured now rather than retrofitted, because breaking them would
make the spike measure the wrong thing: the webview gets `core:default` and
`dialog:allow-open` and **no filesystem capability**; every path is re-resolved
and re-checked against the root at the moment of use, not only at open; and
opening a folder writes nothing into it, with the chosen path persisted in app
data.

The identifier is `br.com.samirhv.notes.spike`, suffixed deliberately. The
production identifier is still open, it fixes the app-data path on three
operating systems, and changing it later strands the state of everyone who
installed — a spike must neither squat on it nor pollute its directory.

`apps/notes-app/README.md` stops saying the app cannot run and starts saying what
it is not: no `BaseRev`, so a write can still overwrite a concurrent external
change; no identity registry, no draft recovery, no watcher, no byte policy. That
list is milestone 0.1a, and naming it here is what keeps the spike from being
mistaken for a first draft of it.

## 0.3.6 - amend ADR-004: index.db lives in app data, not in the workspace

ADR-012, written as an **amendment** rather than a reversal, because ADR-004's
rule was right and only its example was wrong. `.notes/` stays what ADR-004 made
it — optional, deletable, holding nothing whose loss costs a note — and its test
is untouched. One file moves out.

The reason is not that the index is rebuildable; it is that users keep their
folders inside Dropbox, iCloud Drive, OneDrive, Nextcloud and Syncthing, and
those tools copy files whenever they change with no knowledge of transactions.
**An active SQLite database copied mid-transaction is not stale, it is corrupt**,
and on the provider's side that corruption is what other devices download. Being
rebuildable is exactly why nobody would notice: the app reindexes, the provider
copies again, and the loop repeats with no error anyone can act on. A `-wal` file
copied apart from its database is the same failure wearing another name.

Recorded with its cost: "delete `.notes/` to force a reindex" stops being the
recovery path, so an explicit reindex command has to exist; and the app now keeps
per-workspace state the user cannot see from their file manager, which has to be
discoverable rather than folklore.

## 0.3.5 - propose ARCHITECTURE.md, closing the SCOPE §20 items 0.1a needs

`.continue/ARCHITECTURE.md`, v0.1, a proposal awaiting review. It closes the
three items SCOPE §20 delegates to it that milestone 0.1a cannot start without:
the persistent-state schemas (§20.1), the Tauri command contract and the core
error model (§20.2), and the `Caps` mapping per backend (§20.6). The other four
are left alone because they do not block 0.1a.

It goes in the queue, in Portuguese, because it describes something that does not
exist — the `QUEUE-RULE` block, not a judgement call.

Three things it settles that the SCOPE could not have known it left open:

**A global file is missing from the §6.1 layout.** Keying a `WorkspaceId` by the
canonical root path and persisting the last workspace are both data that cannot
live inside `workspaces/<WorkspaceId>/` — you need the index before you have the
id. `workspaces.json` is proposed alongside it.

**`registry.json` is needed at 0.1a, and not for the reason it looks like.**
Nothing consumes `NoteId` until 0.1b, so the registry looks deferrable. It is
not, because a suspended draft has to know which note it belongs to: keyed by
path, an external rename while the draft is suspended orphans it — and an
external rename during suspension is precisely the situation that produces
drafts. The 0.1a acceptance criterion "buffer recoverable on reopen" would fail
in the case that matters most.

**Capability detection cannot probe.** The reliable way to know whether `rename`
is atomic on a given root is to write a temp file and try. SCOPE §2.3 forbids
that — opening a folder must not modify it — and 0.1a has the literal acceptance
criterion "opening a folder creates no file in it". So caps are derived read-only
from the filesystem type, with an unknown type falling back to the conservative
profile. A FUSE mount that does support atomic rename will be treated as though
it does not; that is the cheaper mistake.

The document also argues one thing against the instruction that asked for it:
`notes-markdown` has no consumer at 0.1a. Front matter is preserved byte for byte
there, which is the `notes-fs` byte policy rather than parsing, and CodeMirror's
highlighting is explicitly not the semantic authority. Its first real consumer is
the 0.1b preview.

Four questions are held open at its §5 — the bundle identifier above all, since
it fixes the app-data path on three operating systems and changing it later
strands the state of everyone who already installed. No ADR is written yet:
writing `ACCEPTED` decisions for a proposal nobody has reviewed would be the
paperwork imitating the decision.

## 0.3.4 - stop restating the queue rule now that a block carries it

`0.3.2` took the queue rule to repodocs and it came back as the regenerated
`QUEUE-RULE` block. Four places in this repository still restated it as a local
override, which is one rule with two sources — the exact thing that commit
removed — and three of them now said something false: that the fleet rule does
not apply here, when the fleet had adopted this one.

Golden rules 1 and 2 collapse into one that points at the block and says **do not
restate it here**; the list renumbers to nine. The freed slot goes to the rule
that is genuinely local and is in no block: **an `ACTIVE` document in `docs/`
wins a contradiction, a `PROPOSED` one does not** — the queue is the authority on
intent while both exist. `.continue/README.md` and `docs/README.md` lose their
copies the same way and keep only what is theirs: that the queue's README is the
one file in the folder that is not queue material, and so stays in English while
the items around it do not.

The ADR bodies are untouched. Their status lines already record the fleet
adoption, and `0.3.2` put it there; rewriting a decision's Context and
Consequences to match what happened afterwards would turn the log into a
description of the present rather than a record of what was decided and why.

## 0.3.3 - commit the 0.0 spike scaffold, unfinished and parked

The Cargo workspace, and the frontend half of the 0.0 spike application:
`apps/notes-app/` with Vite, React, TypeScript and a CodeMirror 6 host, plus a
diagnostics panel that exists because the spike's product is evidence rather
than software.

**It is committed incomplete, on purpose, and says so in three places** — the
status line of `apps/notes-app/README.md`, a table of what is written against
what is missing, and this entry. The Rust half does not exist: `src/api.ts`
declares five Tauri commands and none of them is implemented, so the application
cannot run. `npm install` and `cargo build` have never been executed against it.
Committing it beats leaving it in a working tree nobody else can see, which is
the failure this repository has already paid for once at `0.2.0`; pretending it
works would be a different and worse failure.

The design is recorded even where the code is not: the Wayland + NVIDIA
`WEBKIT_DISABLE_DMABUF_RENDERER` detection is 0.0's first acceptance criterion,
it belongs in the missing `src-tauri/src/lib.rs` before the webview is created,
and the README says exactly that so the next session does not rediscover it.

Two rules are honoured in the frontend from the start rather than retrofitted:
no filesystem capability is granted to the webview, so every read and write in
`api.ts` is a call into the core (SCOPE §2.5); and the editor adds nothing to
input handling, because the mobile acceptance criterion is measuring the
platform's IME, not ours.

`.gitignore` gains `target/`, `node_modules/`, `dist/` and `.vite/`. That file
requires an ADR for any exception beyond secrets, so ADR-011 owes it one — the
line is written with a pointer, and the ADR follows in the architecture pass
rather than being waved through as obvious.

0.0 cannot be closed from this machine: its acceptance needs Arch/Wayland/NVIDIA,
an iPhone and an Android device.

## 0.3.1 - take SCOPE_final.md into the queue as the version to build

`.continue/SCOPE_final.md` — the owner's v2.0 specification, in Portuguese, as
[ADR-010](docs/decisions.md#adr-010--continue-is-written-in-portuguese-everything-else-is-english)
provides. It supersedes the two v1 drafts beside it and is the document the
application gets built from. Committed on arrival, because the rule that nothing
leaves the queue uncommitted is worth as little as its counterpart on the way in
— the v1 drafts were lost at `0.2.0` precisely for want of this commit.

It closes decisions the v1 left open, and several of them contradict ADRs that
are currently `ACTIVE`: identity lives in the app's own registry and **no `id`
is ever written into a `.md`**, not even when sync is switched on; the content
hash stops being identity and becomes a correlation signal with explicit
ambiguity rules; data outside the notes splits into three categories where only
the derived one is disposable, which moves `index.db` out of the workspace by
default — an active SQLite database copied mid-transaction by Dropbox or iCloud
is a corrupt database; a concurrency guard ships with autosave at 0.1a rather
than with sync; and a timeboxed 0.0 spike now precedes 0.1a.

Those reversals are not applied in this commit. An ADR is reversed by an ADR,
and this one only records the arrival of the document that argues for it.

## 0.3.0 - mark the unbuilt specifications as PROPOSED

`product.md`, `architecture.md` and `roadmap.md` were written at `0.2.0` and
marked `ACTIVE`, which claimed they described something that exists. They
describe an application with no code. They are now `PROPOSED`, each carrying the
same header: nothing here has been built, the specification still lives in
`.continue/`, **the queue is the authority on intent while both exist**, and a
section becomes `ACTIVE` when its code exists and works.

That resolves the duplication ADR-009 creates rather than pretending it is not
there. The same subject is in the queue in Portuguese and in `docs/` in English,
and the pair only stays honest if the direction of authority is written on the
face of the document — otherwise the next reader picks whichever they opened
first. `.continue/README.md` states the same rule from its side: an `ACTIVE`
document in `docs/` wins a contradiction, a `PROPOSED` one does not.

`decisions.md` stays `ACTIVE`, deliberately. A decision exists the moment it is
taken — the ADRs are the artefact, not a description of a future one — and it is
the record that stops a settled direction being re-litigated during exactly the
long stretch of a project where nothing has been built and everything is still
arguable.

Golden rule 4 already said an undeclared status is read as `ACTIVE` and that
this is "exactly the failure mode". Three documents were sitting in it.

## 0.2.1 - restore the scope drafts to the queue

`0.2.0` deleted `.continue/scope.md` and
`.continue/scope.md — Aplicativo Markdown Local-First.md` on the reading that
writing them up in `docs/` had finished them. That reading is wrong for this
repository: an item leaves the queue when it has been **built**, not when it has
been documented. Nothing in those two files exists as code, so they belong in the
queue, and they are back in it.

They had never been committed, so they were not recoverable from the history —
they are reconstructed here from the session that deleted them, and are content-
complete rather than byte-identical to the originals.

The queue's "where things went" table is corrected too: it claimed the drafts had
migrated to `docs/`, which was the same mistake stated as fact.

The rule this violated is not yet written down anywhere — that is the next
commit, and it is why this one only repairs.

## 0.2.0 - adopt the scope in the agent instructions and empty the queue

The last block of the conversion: making the documents the repository actually
reads agree with the four that were just written.

`CLAUDE.md` and `AGENTS.md` had `_to be filled in._` in all three identity slots.
They now carry the stack, the repository layout and — the part worth having — a
list of things not to do without an ADR reversing the one named: no note stored
anywhere but as a `.md` file, no metadata written into a user's note that the
user did not ask for, no file identified by path plus `modified_at`, no
listening port in the desktop app, no touching `.git/` in a workspace. An
instruction file that only describes the project is a file an agent skims; one
that names the five ways to break it is one that changes behaviour.

The `X`/`Y`/`Z` bump triggers stopped being the skeleton's examples and became
this project's, in both the twins and `docs/versioning.md`. A `Y` here is a
completed roadmap milestone, a new crate, a change to the `FileSystemAdapter`
surface, an index-schema change forcing a reindex, or an ADR reversing an
earlier one. Both places also state that milestone numbers are not versions:
`0.3` in the roadmap and `0.3.0` in `version.md` will otherwise be read as the
same thing, and they are not kept in step.

`README.md` describes what the project is rather than what it was going to be,
and says plainly that there is no application code here yet — the pre-flight in
`docs/runbook.md` §6 asks for exactly that, and this repository is public.

`.continue/` is empty of drafts. The two scope files are recorded in its "where
things went" table with links to what replaced them. **They were never committed,
so they are not in the history** — their content lives in `docs/`, translated and
split, and nowhere else. The three questions that were open in the queue are
closed and named against the ADRs that answered them, so they are reversed by a
new ADR rather than re-opened as a queue item.

## 0.1.1 - rename the project to notes

The project was called `franknote` until this commit. The name is dropped
because the `frank-` slot is already taken by a known project in the same space
(`frankmd`), and a name that collides costs more attention than it earns before
a single line of product exists.

`notes` is provisional and deliberately plain: it holds the slot until the
product has a shape worth naming, and renaming again is cheap for as long as
there is nothing but documentation here.

The rename went through GitHub's own rename, so the old URL redirects and any
link already pointing at `franknote` keeps working. The hook escape variable
followed the name — `FRANKNOTE_NO_HOOK` is now `NOTES_NO_HOOK`, declared at the
top of both hooks and in `docs/versioning.md`.

**The `0.1.0` entry below keeps its original wording.** At that commit the
project was `franknote`, and this file is not rewritten — a changelog that
retro-names its own history stops being a record of what happened.

## 0.1.0 - initial documentation structure

<!-- Replace this entry. The heading IS the commit subject, so write it in
     English, in the format `X.Y.Z - description`. The body is prose: what
     changed, why, and what you measured — not a bullet list. -->

First commit of franknote, a desktop app for writing Markdown, standalone and optionally linked to a public Git repository.

The documentation skeleton comes from the fleet standard at
[samirhvbr/repodocs](https://github.com/samirhvbr/repodocs) — the norm itself
lives there and is **not** copied into this repository, so there is one place to
change it.

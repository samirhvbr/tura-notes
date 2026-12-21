# Loop status

> Written by hand on 10/12/2026, with the repository at `1.13.3` (D09-06); its
> feed lines corrected on 21/12/2026, at `1.14.15`. The loop writes this file
> when a round ends and again when one is armed, so the next `armar` replaces
> this text. Until then it says what is true now; what it
> said before was true on 23/09 and stayed after it stopped being the whole story.

- **The loop is not armed**, and has not been since 23/09/2026. Its last round,
  round 7, was armed and closed that day, with *escopo esgotado*: 126 items done
  and the rest waiting for the owner, a device or the MacBook. `STATE.json` still
  holds that round, which is the loop's own record and is left as it is.
- **Rounds 8 to 11** (24/09 to 08/10) were written into `QUEUE.md` after that and
  worked by sessions without arming the loop. That is why `entries/` and
  `INDEX.md` stop at #0033, the last stop of round 7.
- **There is no round 12.** From 08/10 the work has been set by the owner's board,
  <https://claude.ai/artifact/Vr8WJEfiinAfji3H7Et4Md>: its findings (*Pendente*),
  its questions and one document per item in `tasks/`. What was built is in
  `CHANGELOG.md`, not in `QUEUE.md`.
- **Still open in `QUEUE.md` on 10/12:** two items and eight parked lines, against
  160 done.
  - `R8-03`, the Linux feed at each minor: the `.deb` and AppImage feeds serve
    `1.14.12` since 11/12, with macOS (read from outside on 21/12,
    `docs/updater.md`); `1.13.0` and `1.14.0` never reached them, because
    `tools/build-linux.sh` runs only on Linux.
  - `R10-03b`, the `tura://` handler: not built. The app has no deep-link or
    single-instance plugin.
  - Parked, and still waiting: `R7-08` (listed twice), `R8-01`, `R10-05`, and the
    owner's acceptance walks.
  - Parked, and no longer true as written: the server signature it names is now
    `1.13.0`, not `1.9.0` (D09-04 on the board); the macOS feed is in step with
    Linux at `1.14.12` (21/12), not at `1.7.21`; and `R10-04` is done, since the
    site's pull request #7 merged on 09/10.

To start a round: `./.loop/loop.sh <session-id>`.

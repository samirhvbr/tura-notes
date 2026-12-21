# `.continue/` — the queue

> **Status:** `ACTIVE` · Last reviewed 21/12/2026, repository at `1.14.15` —
> the desktop-update row rewritten for the feeds read from outside on 21/12; the
> 0.4 row as rewritten at `1.14.13` for the iOS folder picker; every other row as
> checked against what it names at `1.14.11`. `tools/queue-stamp.sh` fails
> the gate when this file changes and this line still names an older version.
>
> It said *"last reviewed 05/11/2026, repository at `1.11.27`"* until then, with
> the repository fifty versions ahead (D09-06). The script only looks when the
> file changes, so the date ages without an alarm; a row-by-row review is the
> fix, and this is one.

This folder contains only work that has not been completed. Implemented
contracts, measurements and delivery history live in [`../docs/`](../docs/) and
[`../CHANGELOG.md`](../CHANGELOG.md).

The queue rules live in the `QUEUE-RULE` block in
[`../CLAUDE.md`](../CLAUDE.md). This README is its English index; queue items
are in Portuguese.

**Since 08/10 the day-to-day list is the owner's board**,
<https://claude.ai/artifact/Vr8WJEfiinAfji3H7Et4Md>: findings measured in review
and not yet built (*Pendente*, one document per item in its `tasks/`), the
questions that wait for the owner (*Decisões*) and the owner's own acts. A row
below names the board's item where one tracks the same work. Neither replaces
the other: this folder holds the milestones' unbuilt work, the board holds
what a review found and what the owner has to decide.

## Work remaining

| Item | What remains | Who unblocks it |
|---|---|---|
| **Atualização desktop** | **Measured from outside on 21/12 at 18:35 UTC**: `darwin-aarch64-app`, `linux-x86_64-deb` and `linux-x86_64-appimage` all at `1.14.12`, signed on 11/12 between 22:07 and 22:10 UTC, and `linux-x86_64-rpm` at `1.11.17` (signed 16/10): the Linux publish builds `.deb` and AppImage unless told otherwise, so the rpm feed stopped (board D09-05). Each `1.14.12` payload verifies with `tools/updater-verify` against the pinned key as `1.14.12` and is refused as `1.14.11`, and `/p/tura-notes` lists `1.14.12` as the latest release with the same SHA-256 values. Nothing after `1.14.12` is in a feed; the next Linux publish is the owner's, since it runs only on Linux, from the owner's machine (board R8-03). Publishing and the key are no longer missing (the key is `~/.config/tura-notes/updater.key`). **What remains is the acceptance, which no script infers:** an installed upgrade between two versions on macOS, AppImage, deb and rpm, and checking that the `1.6.1` `.deb` removes the pre-`1.0.0` `notes` package on the machine that still has it (ADR-082). Answered on 24/09: installation stays explicit (R8-02), and the loop publishes the Linux feed at each minor from a clean worktree (R8-03). **An installed 1.6.x cannot install any update** (its editor barrier, fixed in 1.7.0), so the machine still on `1.6.100` leaves it by hand once — [OWNER-ACTS.md §5](../docs/OWNER-ACTS.md#5-leave-16x-by-hand-once). Full state in [updater.md](../docs/updater.md#what-is-published-measured-from-outside--21122026) | Samir · board OWNER_updater, R8-03, D09-05 |
| [0.6 — sync](0.6-sync.md) | Aceite do dono em duas máquinas com build instalada, passo a passo em [ACCEPTANCE-0.6.md](../docs/ACCEPTANCE-0.6.md). A metade móvel espera o 0.4 produzir aplicativo instalável — até lá as linhas de aparelho não têm onde rodar. **E o `0.6-sync.md` carrega uma lacuna além do aceite:** retenção mais ampla, ciclo de vida no celular e aceitação de dispositivo são nomeados como abertos no `CLAUDE.md` e em duas seções do `SYNC-0.6.md`, e não estão especificados em lugar nenhum — as três perguntas que decidiam isso foram **respondidas em 23/09** (ADR-086, 087, 088) e viraram trabalho da rodada 7: R7-05 (retencao) feito em 1.8.42; R7-04 (ADR-096, accepted 24/09) is built: server routes in 1.8.66, the app's device list and revocation in 1.9.0; R7-08 waits for a device. On 10/12 none of the 29 rows of the walk is ticked | Samir · board OWNER_walks |
| **0.4 — mobile** | **O que saiu entre 1.6.11 e 1.6.17:** projeto Android gerado e commitado, ponto de entrada mobile, CI checando o core nos quatro ABIs e a casca em arm64, gaveta e editor em largura cheia abaixo de 720px, barra de Markdown para teclado virtual, contrato do adaptador SAF em [MOBILE-0.4.md](../docs/MOBILE-0.4.md), e o aviso de backend não atômico na abertura. **O que resta, e quase tudo precisa de aparelho:** implementar o adaptador SAF com autorização persistida e o comportamento de revogação, documento movido, provedor offline e reautorização; polling com orçamento; fluxos de container e flush em segundo plano; entrada real de teclado virtual (acento, tecla morta, IME, seleção, colar, desfazer); no iOS, a coordenação de arquivos (`NSFileCoordinator`) para pastas do iCloud Drive; e o aceite em dispositivo físico, com assinatura de distribuição e TestFlight. **None of it has been seen running on a device or from an installed build.** The Apple project reached `master` at `1.14.8`, from the branch `backup/ios-bringup`, and CI checks the iOS shell with `cargo check`, which links nothing. Observations exist, and they are not acceptance: debug builds ran in the iOS Simulator on the MacBook on 12/10 and 11/12, and what worked and what did not is in `ACCEPTANCE-0.4.md`. Three things the Simulator showed on 11/12 are fixed: the workspace found again after the container moves (`1.14.9`), the keyboard zoom and sideways shift (`1.14.10`), and desktop wording on the phone (`1.14.11`). Since `1.14.13` "Open Folder" on iOS is the system picker, with the folder remembered by a security-scoped bookmark in the app's own data, followed when renamed or moved, and asked for again when unreachable ([IOS-0.4.md](../docs/IOS-0.4.md)); seen in the Simulator only. Android has not run: this Mac has no Android SDK, and installing it is the owner's act (OWNER-ACTS §4). The firmware bit that kept the x86_64 emulator off this machine (`SVMDIS`, [OWNER-ACTS.md §3](../docs/OWNER-ACTS.md)) no longer decides anything: since ADR-092 (23/09) the emulator and the Simulator run on the owner's MacBook, where the Android emulator needs no KVM, and the physical device is an Android over USB — [OWNER-ACTS.md §4](../docs/OWNER-ACTS.md#4-run-milestone-04-on-the-macbook). Polling with a budget waits for the SAF adapter, the only one that would declare a budget other than today's 5 s (R8-01). Line-by-line detail in [ACCEPTANCE-0.4.md](../docs/ACCEPTANCE-0.4.md) | Samir (MacBook) / Mobile agent · board OWNER_macbook |
| [0.1d — interface acceptance](0.1d-interface.md) | Installed-release owner walk and repeat on the next minor release (`X.Y.0`) | Samir · board OWNER_walks, OWNER_guide |
| [0.2 — index acceptance](0.2-indice.md) | Installed-release owner walk and repeat on the next minor release (`X.Y.0`) | Samir · board OWNER_walks |
| **0.3 — knowledge and local agents acceptance** | Installed-release owner walk and repeat on the next minor release (`X.Y.0`); see [ACCEPTANCE-0.3.md](../docs/ACCEPTANCE-0.3.md) | Samir · board OWNER_walks |
| **0.7 — MCP remoto, aceite** | Passeio a partir de um cliente MCP de verdade, que é a única parte que `server/tests/mcp.py` não cobre; passo a passo em [ACCEPTANCE-0.7.md](../docs/ACCEPTANCE-0.7.md). A linha M2 é a que pode virar ADR: o contrato recusa abrir SSE, e o primeiro cliente que exigir um decide se isso se mantém | Samir · board OWNER_walks |
| **0.5 — self-hosting acceptance** | Installed-release owner walk and repeat on the next minor release (`X.Y.0`); see [ACCEPTANCE-0.5.md](../docs/ACCEPTANCE-0.5.md) | Samir · board OWNER_walks |
| **Windows intermitente no CI** | One left: `received_bytes_remain_pending_until_explicit_application` (`control.rs`), the peer's log at 3 where 4 is expected, Windows only and not every time (red 1.4.3, green 1.4.4, red 1.4.5). `#[cfg_attr(windows, ignore)]` since 1.5.0, intact on Linux and macOS. **Since 1.8.65 the failing assertion names the guard**: it prints every reason the new-note capture can have for taking nothing, with each inventory file and the note it matched. The owner chose to run it on a Windows machine (24/09); the steps are [OWNER-ACTS.md §6](../docs/OWNER-ACTS.md#6-run-the-windows-intermittent-on-a-windows-machine). Remove the attribute when the cause is fixed; **it is still there on 10/12** | Samir (Windows machine) · board OWNER_windows |
| **Anexos minor perdidos no Build** | A causa está corrigida em 1.5.5. Resta recuperar o 1.4.0, que está com zero anexos (medido em 10/12) enquanto 1.5.0 e 1.6.0 têm catorze — e enquanto estiver, `deploy-server.sh` deriva `X.Y.0` e baixaria um arquivo inexistente. **Comando e verificação em [OWNER-ACTS.md](../docs/OWNER-ACTS.md) §2** | Samir · board OWNER_140 |
| [AI assistant](assistente-ia.md) | **Built in 1.10.0 to 1.10.5, and SHVIA as a third provider in 1.11.6** (the `notes-ai` crate, the three providers, keys in the system keychain, the chat, edits with a single undo, `docs/AI.md`). What remains is the owner's walk with a real key and a real model, [ACCEPTANCE-AI.md](../docs/ACCEPTANCE-AI.md): no test has spoken to a provider, and no row is ticked on 10/12 (the owner reported on 16/10 that it works; that is a report, not a tick). The spec leaves this folder when that walk passes ([ADR-100](../docs/decisions.md#adr-100--an-opt-in-ai-assistant-calls-the-provider-from-rust-keeps-the-key-in-the-system-keychain-and-edits-the-open-note-through-the-editor)) | Samir · board OWNER_walks |
| **Remote folder and sign-in with the site** | **Built in 1.9.8 to 1.11.0** (ADR-099, 102, 104, 105, 106): editing the server's notes in place, following the server every ten seconds, rename and folders in the tree (real, empty ones included, from a 1.11.0 server), and the desktop half of signing in to the owner's site, in the remote panel and in Device sync. What remains is the owner's walk against the deployed server, [ACCEPTANCE-remote.md](../docs/ACCEPTANCE-remote.md) (25 rows, none ticked on 10/12); the `tura://` handler (R10-03b): built for macOS in 1.13.5, where the link brings the app back and finishes the sign-in; Linux and Windows still paste the address and wait for a test in a Linux session (one running instance, and a restart after an update); the owner's end-to-end sign-in through the site, rows 20 to 23 of the same walk, which on macOS can be walked from an installed build since 10/12, when the macOS feed reached `1.14.0`. The server's deploy of 1.11.0 is done, and so are the site's three routes: the pull request on the site's repository (#7) merged on 09/10 and the routes answer in production ([PAIRING.md](../docs/PAIRING.md)); but client and site have each only met a fake of the other. The mobile glue waits for 0.4 | Implementation, Samir · board OWNER_site, OWNER_remote_save, R10-03b |
| **0.0 — platform spike** | Physical checks on Arch/Wayland/NVIDIA, iPhone and Android; see [SPIKE-0.0.md](../docs/SPIKE-0.0.md) | Samir · board OWNER_walks |

## Current implementation order

1. Finish sync 0.6 according to [0.6-sync.md](0.6-sync.md). The cloud
   deployment it was waiting on is done — `tura.samirhv.com.br` answers as the
   `notes-server` behind its proxy — so what is left there is owner acceptance
   on installed builds and physical devices.
2. Continue the mobile 0.4 track.
3. Perform owner acceptance and platform checks when the required installed
   builds and devices are available.

Remote MCP 0.7 left this list in 1.6.5: `POST /v1/mcp` answers from the same
catalogue, credential and scopes the REST API uses, and the contract is
[MCP-0.7.md](../docs/MCP-0.7.md), now `ACTIVE`.

## Where the delivered record lives

| Subject | Record |
|---|---|
| Product specification | [SCOPE.md](../docs/SCOPE.md) |
| Implemented architecture | [ARCHITECTURE.md](../docs/ARCHITECTURE.md) |
| Milestone delivery order | [roadmap.md](../docs/roadmap.md) |
| Sync contract and implementation history | [SYNC-0.6.md](../docs/SYNC-0.6.md) |
| Remote MCP contract | [MCP-0.7.md](../docs/MCP-0.7.md) |
| Older planning drafts | [docs/history/](../docs/history/) |
| Version-by-version history | [CHANGELOG.md](../CHANGELOG.md) |

No manual acceptance is inferred from CI, unit tests or command-line checks.

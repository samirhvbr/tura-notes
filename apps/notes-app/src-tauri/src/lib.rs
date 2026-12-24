//! The Tauri shell. Thin by rule (ADR-003): it wires commands to `notes-core`
//! and holds no policy of its own.

mod ai;
mod ai_chat;
mod asset;
mod commands;
mod credentials;
#[cfg(target_os = "ios")]
mod ios_folder;
pub mod linux;
mod pairing;
mod updater;

use std::sync::Mutex;

use commands::{App, DmabufReport};
use notes_core::WorkspaceService;

/// The one entry point, for every platform.
///
/// On desktop `main.rs` calls this. On Android and iOS there is no `main`: the
/// generated project's activity loads this library and calls the symbol the
/// macro exports, which is why the attribute is `cfg_attr(mobile, ...)` rather
/// than a second function — ADR-042 keeps mobile inside this application, and a
/// separate mobile entry would be the beginning of a second one.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // The service is built before the window so the settings that govern the
    // WebView are readable before it exists. A settings file that cannot be read
    // yields defaults, and the default is `auto` — never `off`.
    let service = WorkspaceService::new().expect("resolve the data directory");
    let network = notes_sync_client::control::Controller::new(service.data_dir());
    let remote = std::sync::Arc::new(notes_sync_client::notes::RemoteFolder::new(
        service.data_dir(),
    ));
    let setting = service.settings().linux.webkit_dmabuf_workaround.clone();

    // Before `tauri::Builder`, and therefore before any WebView: WebKit reads
    // the variable when it creates one.
    let decision = linux::apply(&setting);
    eprintln!("[notes] dmabuf: {}", decision.explanation);

    tauri::Builder::default()
        // Window lifecycle, logged.
        //
        // A window that disappears with the process exiting **0** is not a
        // crash: Tauri ends its event loop when the last window is gone, so
        // "closed" and "destroyed by something else" are indistinguishable from
        // outside. This says which, and who asked — without it the next
        // occurrence is as undiagnosable as the first.
        .on_window_event(|window, event| match event {
            tauri::WindowEvent::CloseRequested { api, .. } => {
                eprintln!("[notes] window {}: close requested", window.label());
                #[cfg(desktop)]
                if window.label() == "main" {
                    use tauri::Emitter;
                    // Hold close even before the webview's listener is ready.
                    // The editor destroys the window after protecting its text.
                    api.prevent_close();
                    if let Err(error) = window.emit("notes://close-requested", ()) {
                        eprintln!("[notes] could not notify the editor of close: {error}");
                    }
                }
                #[cfg(not(desktop))]
                let _ = api;
            }
            tauri::WindowEvent::Destroyed => {
                eprintln!("[notes] window {}: destroyed", window.label());
            }
            tauri::WindowEvent::Focused(f) => {
                eprintln!("[notes] window {}: focused={f}", window.label());
            }
            _ => {}
        })
        .setup(|app| {
            // The keychain the device credential is read from (ADR-105). Installed
            // before anything connects, so a configuration that names a
            // `keychain:` credential finds it.
            notes_sync_client::remote::install_credential_store(std::sync::Arc::new(
                credentials::SystemCredentials,
            ));
            // Every use of `app` below is behind `cfg(desktop)`, so on Android
            // and iOS the binding is unused and `-D warnings` turns that into a
            // build failure. Naming it `_app` would then read as "unused" on the
            // platform where it is used the most.
            let _ = &app;
            // iOS moves the application's container across reinstalls, updates
            // and restores, so a workspace in the app's own `Documents` is
            // remembered by its place there, not only by its absolute path.
            // Named before the page loads, so the first restore already finds
            // it. A failure leaves the absolute path, the behavior up to 1.14.8.
            #[cfg(target_os = "ios")]
            {
                use tauri::Manager;
                let named = app
                    .path()
                    .document_dir()
                    .map_err(|e| e.to_string())
                    .and_then(|documents| {
                        let state = app.state::<commands::App>();
                        let mut svc = state.svc.lock().map_err(|e| e.to_string())?;
                        svc.set_sandbox(&documents).map_err(|e| format!("{e:?}"))
                    });
                if let Err(e) = named {
                    eprintln!("[notes] sandbox not named: {e}");
                }
            }
            #[cfg(desktop)]
            {
                use tauri::Manager;
                app.handle()
                    .plugin(tauri_plugin_updater::Builder::new().build())?;
                app.manage(updater::Pending::default());
            }
            // The site's sign-in comes back as a `tura://` link (ADR-105). Only on
            // macOS, where the system hands the link to this running process; the
            // scheme is registered by `tauri.macos.conf.json`, so the Linux and
            // Windows bundles do not claim it. The plugin needs no permission for
            // the page: the link is read here and the page is told only what
            // became of it.
            #[cfg(target_os = "macos")]
            {
                use tauri_plugin_deep_link::DeepLinkExt;
                app.handle().plugin(tauri_plugin_deep_link::init())?;
                let handle = app.handle().clone();
                app.deep_link().on_open_url(move |event| {
                    for link in event.urls() {
                        pairing::on_link(&handle, link.as_str());
                    }
                });
            }
            // Help ▸ About, and it is ours rather than the platform's.
            //
            // Tauri's default menu puts a predefined About in Help on Linux and
            // Windows and leaves Help EMPTY on macOS, where the standard one
            // lives in the application menu. Either way the panel it opens says
            // the name and the version and stops, and the questions that arrive
            // with a problem — which engine is drawing this, where is the data,
            // which folder is open — have no surface at all (ADR-079).
            //
            // So Help is emptied and given its own items, the same on every
            // platform: the Markdown guide, which is how a person who has never
            // written Markdown learns that `#` makes a heading, and About. macOS
            // keeps its own About in the application menu; that one is the
            // system's and is left alone.
            #[cfg(desktop)]
            {
                use tauri::menu::{Menu, MenuItem, MenuItemKind, HELP_SUBMENU_ID};
                use tauri::Emitter;
                let handle = app.handle();
                let menu = Menu::default(handle)?;
                #[cfg(any(target_os = "macos", target_os = "windows"))]
                {
                    // Tauri's default starts with the macOS application menu
                    // or the Windows File menu, and Quit is its last item.
                    // Keep its platform label and accelerator but route it
                    // through the same close guard as the window button.
                    let Some(MenuItemKind::Submenu(app_menu)) = menu.items()?.into_iter().next()
                    else {
                        return Err("missing desktop application menu".into());
                    };
                    let Some(MenuItemKind::Predefined(quit)) = app_menu.items()?.pop() else {
                        return Err("missing native Quit menu item".into());
                    };
                    let label = quit.text()?;
                    app_menu.remove(&quit)?;
                    app_menu.append(&MenuItem::with_id(
                        handle,
                        "guarded-quit",
                        label,
                        true,
                        Some("CmdOrCtrl+Q"),
                    )?)?;
                }
                // Appending to the default rather than building a menu: the
                // default carries Edit with cut, copy, paste and select-all, and
                // a WebView whose menu loses those loses the shortcuts too.
                if let Some(MenuItemKind::Submenu(help)) = menu.get(HELP_SUBMENU_ID) {
                    while help.remove_at(0)?.is_some() {}
                    help.append(&MenuItem::with_id(
                        handle,
                        "markdown-guide",
                        "Markdown Guide",
                        true,
                        None::<&str>,
                    )?)?;
                    help.append(&MenuItem::with_id(
                        handle,
                        "about",
                        "About Tura Notes",
                        true,
                        None::<&str>,
                    )?)?;
                }
                app.set_menu(menu)?;
                // The shell routes native menu actions to the window or webview.
                app.on_menu_event(|app, event| {
                    #[cfg(any(target_os = "macos", target_os = "windows"))]
                    if event.id() == "guarded-quit" {
                        use tauri::Manager;
                        if let Some(window) = app.get_webview_window("main") {
                            if let Err(error) = window.close() {
                                eprintln!("[notes] could not request window close: {error}");
                            }
                        }
                        return;
                    }
                    if event.id() == "about" {
                        let _ = app.emit("menu://about", ());
                    } else if event.id() == "markdown-guide" {
                        let _ = app.emit("menu://markdown-guide", ());
                    }
                });
            }
            Ok(())
        })
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .manage(App {
            svc: Mutex::new(service),
            received: Mutex::new(None),
            ai_chats: Mutex::new(std::collections::HashMap::new()),
            pairing: Mutex::new(None),
            network,
            remote,
            dmabuf: DmabufReport {
                applied: decision.applied,
                explanation: decision.explanation,
            },
        })
        // The `notes-asset://` scheme, and the second entry point into the
        // workspace (`docs/ARCHITECTURE.md` §10). It resolves nothing itself:
        // the path goes to `notes-core`, which applies the same root jail as
        // every command, and only image types come back.
        .register_uri_scheme_protocol("notes-asset", asset::serve)
        .invoke_handler(tauri::generate_handler![
            commands::env_report,
            commands::remote_config_get,
            commands::remote_config_set,
            commands::remote_probe,
            commands::remote_list,
            commands::remote_create_folder,
            commands::remote_open,
            commands::remote_save,
            commands::remote_create,
            commands::remote_rename,
            commands::remote_delete,
            commands::remote_merge,
            pairing::pair_begin,
            pairing::pair_finish,
            pairing::pair_signed_in,
            pairing::pair_sign_out,
            commands::remote_render,
            updater::update_check,
            updater::update_install,
            commands::sync_control_status,
            commands::sync_control_configure,
            commands::sync_control_conditions,
            commands::sync_control_run,
            commands::sync_control_pause,
            commands::sync_control_probe,
            commands::sync_control_devices,
            commands::sync_control_revoke_device,
            commands::sync_control_pair,
            commands::sync_control_preview,
            commands::sync_control_confirm,
            commands::sync_control_apply,
            commands::sync_control_capture,
            commands::sync_control_recapture,
            commands::sync_control_resolve,
            commands::sync_control_export,
            commands::sync_open,
            commands::sync_apply,
            commands::sync_reload,
            commands::sync_recovery_restart,
            commands::knowledge_get,
            commands::wiki_candidates,
            commands::metadata_get,
            commands::attachment_import,
            commands::reference_preview,
            commands::reference_apply,
            commands::index_start,
            commands::index_status,
            commands::index_cancel,
            commands::recent_notes,
            commands::sandbox_root,
            commands::workspace_open,
            commands::markdown_render,
            commands::markdown_outline,
            commands::markdown_guide,
            commands::markdown_remote_images_set,
            commands::workspace_create,
            commands::workspace_restore_last,
            commands::workspace_pick_folder,
            commands::workspace_open_picked,
            commands::workspace_pick_discard,
            commands::workspace_reopen,
            commands::workspace_recent,
            commands::workspace_forget,
            commands::app_data_remove,
            commands::workspace_close,
            commands::tree_list,
            commands::note_open,
            commands::note_save,
            commands::note_flush,
            commands::note_reload,
            commands::note_close,
            commands::note_convert_eol,
            commands::conflict_resolve,
            commands::conflict_list,
            commands::shell_open,
            commands::page_print,
            commands::note_create,
            commands::pdf_extract,
            commands::pdf_save,
            commands::dir_create,
            commands::watch_start,
            commands::watch_status,
            commands::reconcile_tick,
            commands::reconcile_all,
            commands::entry_rename,
            commands::entry_move,
            commands::entry_duplicate,
            commands::entry_delete,
            commands::draft_write,
            commands::draft_list,
            commands::draft_list_missing_notes,
            commands::draft_recover_missing_note,
            commands::draft_resolve,
            commands::quick_open,
            commands::search_start,
            commands::search_poll,
            commands::search_cancel,
            commands::session_get,
            commands::session_save,
            commands::settings_get,
            commands::settings_set,
            ai::ai_overview,
            ai::ai_set_enabled,
            ai::ai_provider_save,
            ai::ai_provider_remove,
            ai::ai_set_default,
            ai::ai_key_set,
            ai::ai_key_clear,
            ai::ai_test,
            ai::ai_shvia_catalog,
            ai_chat::ai_chat_start,
            ai_chat::ai_chat_cancel,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

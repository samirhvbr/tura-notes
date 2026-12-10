//! Signing in to the owner's site from the application (ADR-105,
//! `docs/PAIRING.md`): the commands the page calls, over `notes_sync_client::pairing`.
//!
//! The page never sees the secret and never holds the flow's verifier: both stay
//! here, in the one pending sign-in the application keeps. The page gets the
//! address to send the browser to, and later, when the browser has come back, the
//! address it came back to goes the other way and what returns is where to
//! connect and a `keychain:` reference to put where a credential file goes.
//!
//! The address comes back one of two ways, and both end in [`pair_finish`]. The
//! person pastes it into the sign-in panel, or, on macOS, the system hands the
//! `tura://` link to the running application ([`on_link`]). A link is kept only
//! for the sign-in this application started, with that sign-in's `state`
//! ([`deliver`]), because any web page can open one; the page is told only what
//! became of it, never the link.

use crate::commands::App;
use notes_model::CoreError;
use notes_sync_client::pairing::{self, Paired, Pending};
use notes_sync_client::remote::KEYCHAIN_PREFIX;
#[cfg(any(target_os = "macos", test))]
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::State;

/// How long the browser may take. The site's code lives two minutes after the
/// person presses Allow; this is for the person to log in, which can take
/// longer, and for a sign-in that was abandoned not to wait for ever.
const WAIT: Duration = Duration::from_secs(15 * 60);

/// The one credential name this application keeps for the site's sign-in.
pub const CREDENTIAL: &str = "site";

/// The sign-in that is waiting for the browser to come back.
pub struct Waiting {
    pending: Pending,
    began: Instant,
    /// The `tura://` link the system handed over for this sign-in, once
    /// [`deliver`] has checked it. It stays here, in Rust: the page is told that
    /// it came and asks for the sign-in to be finished with it.
    returned: Option<String>,
}

/// What became of a `tura://` link the system handed to the application. This,
/// and nothing of the link, is what the page is told.
///
/// Only macOS registers the scheme (`tauri.macos.conf.json`), so elsewhere this
/// and [`deliver`] exist for the tests alone; on Linux and Windows the address
/// is pasted.
#[cfg(any(target_os = "macos", test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkOutcome {
    /// It is the way back of the sign-in this application started: kept, for the
    /// page to finish the sign-in with.
    Returned,
    /// No sign-in is waiting, or it waited too long: refused.
    NoSignIn,
    /// A sign-in is waiting and this is not its way back: refused, and the
    /// sign-in keeps waiting, so a page that fires a link cannot cancel it.
    NotThisSignIn,
}

/// Keep `link` for the waiting sign-in if it is that sign-in's way back.
///
/// Only a sign-in the person started here, still within [`WAIT`], and only with
/// its own `state`. Nothing is exchanged here: that is [`pair_finish`], which
/// checks the address again.
#[cfg(any(target_os = "macos", test))]
pub fn deliver(slot: &Mutex<Option<Waiting>>, link: &str) -> LinkOutcome {
    let Ok(mut waiting) = slot.lock() else {
        return LinkOutcome::NoSignIn;
    };
    match waiting.as_mut() {
        Some(w) if w.began.elapsed() <= WAIT => {
            if w.pending.answers(link) {
                w.returned = Some(link.to_owned());
                LinkOutcome::Returned
            } else {
                LinkOutcome::NotThisSignIn
            }
        }
        _ => LinkOutcome::NoSignIn,
    }
}

/// A `tura://` link the system handed to the running application (macOS: the
/// deep-link plugin, ADR-105). Brings the window to the front and tells the page
/// what became of the link, never the link itself.
#[cfg(target_os = "macos")]
pub fn on_link(app: &tauri::AppHandle, link: &str) {
    use tauri::{Emitter, Manager};
    let outcome = deliver(&app.state::<App>().pairing, link);
    // The outcome only: the link holds the sign-in's code and state.
    eprintln!("[notes] tura:// link: {outcome:?}");
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
    let _ = app.emit_to("main", "pair:link", outcome);
}

/// Start a sign-in. Returns the address to open in the browser.
#[tauri::command]
pub async fn pair_begin(
    app: State<'_, App>,
    site: String,
    label: String,
    allow_private: bool,
) -> Result<String, CoreError> {
    let pending = pairing::begin(&site, &label, allow_private)?;
    let url = pending.authorize_url.clone();
    *app.pairing
        .lock()
        .map_err(|_| CoreError::from(notes_sync_client::Error::Invalid))? = Some(Waiting {
        pending,
        began: Instant::now(),
        returned: None,
    });
    Ok(url)
}

/// Finish the sign-in the browser has come back from, given the address it came
/// back to (`tura://pair?code=…&state=…`), or `None` for the link the system
/// handed over ([`deliver`]). Consumes the pending sign-in whatever happens: a
/// code is single-use, so a failure is a new sign-in and not a retry.
#[tauri::command]
pub async fn pair_finish(
    app: State<'_, App>,
    redirect: Option<String>,
    session: String,
) -> Result<Paired, CoreError> {
    let waiting = app
        .pairing
        .lock()
        .map_err(|_| CoreError::from(notes_sync_client::Error::Invalid))?
        .take();
    let Some(Waiting {
        pending,
        began,
        returned,
    }) = waiting
    else {
        return Err(CoreError::from(notes_sync_client::Error::Invalid));
    };
    if began.elapsed() > WAIT {
        return Err(CoreError::from(notes_sync_client::Error::Invalid));
    }
    let Some(redirect) = redirect.or(returned) else {
        return Err(CoreError::from(notes_sync_client::Error::Invalid));
    };
    let remote = app.remote.clone();
    tauri::async_runtime::spawn_blocking(move || {
        remote.update_credential(&session, &format!("{KEYCHAIN_PREFIX}{CREDENTIAL}"), || {
            pending.finish(&redirect, CREDENTIAL)
        })
    })
    .await
    .map_err(|_| CoreError::from(notes_sync_client::Error::Invalid))?
    .map_err(CoreError::from)
}

/// Whether this device has a credential from the site. A yes or a no: the
/// credential is not returned to anything.
#[tauri::command]
pub async fn pair_signed_in() -> bool {
    tauri::async_runtime::spawn_blocking(|| notes_sync_client::remote::has_credential(CREDENTIAL))
        .await
        .unwrap_or(false)
}

/// Sign out: forget the credential on this device. The credential itself is
/// revoked on the site or from the devices list (ADR-096); until it is, it still
/// works for anyone who has it, and the page says so.
#[tauri::command]
pub async fn pair_sign_out(app: State<'_, App>, session: String) -> Result<(), CoreError> {
    let remote = app.remote.clone();
    tauri::async_runtime::spawn_blocking(move || {
        remote.update_credential(&session, &format!("{KEYCHAIN_PREFIX}{CREDENTIAL}"), || {
            notes_sync_client::remote::forget_credential(CREDENTIAL)
        })
    })
    .await
    .map_err(|_| CoreError::from(notes_sync_client::Error::Invalid))?
    .map_err(CoreError::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sign-in waiting as `pair_begin` leaves it, and its `state`.
    fn started() -> (Mutex<Option<Waiting>>, String) {
        let pending = pairing::begin("https://example.com/", "Mac", false).unwrap();
        let state = pending
            .authorize_url
            .split(['?', '&'])
            .find_map(|pair| pair.strip_prefix("state="))
            .unwrap()
            .to_owned();
        let slot = Mutex::new(Some(Waiting {
            pending,
            began: Instant::now(),
            returned: None,
        }));
        (slot, state)
    }

    fn kept(slot: &Mutex<Option<Waiting>>) -> Option<String> {
        slot.lock()
            .unwrap()
            .as_ref()
            .and_then(|w| w.returned.clone())
    }

    #[test]
    fn a_link_is_kept_only_for_the_sign_in_this_application_started_and_its_state() {
        // No sign-in was started here: whatever the link says, it is refused.
        let none = Mutex::new(None);
        assert_eq!(
            deliver(&none, "tura://pair?code=abc&state=anything"),
            LinkOutcome::NoSignIn
        );
        assert!(none.lock().unwrap().is_none(), "nothing was started by it");

        // A sign-in is waiting, and the link carries another state, or none.
        let (slot, state) = started();
        for other in [
            "tura://pair?code=abc&state=someone-elses".to_owned(),
            "tura://pair?code=abc".to_owned(),
            format!("tura://pair?code=abc&state={state}x"),
            format!("tura://other?code=abc&state={state}"),
        ] {
            assert_eq!(
                deliver(&slot, &other),
                LinkOutcome::NotThisSignIn,
                "{other}"
            );
            assert_eq!(kept(&slot), None, "{other} was not kept");
        }
        assert!(slot.lock().unwrap().is_some(), "the sign-in keeps waiting");

        // Its own state: kept, for pair_finish to use.
        let link = format!("tura://pair?code=abc&state={state}");
        assert_eq!(deliver(&slot, &link), LinkOutcome::Returned);
        assert_eq!(kept(&slot).as_deref(), Some(link.as_str()));
        // The site saying the person declined is this sign-in's answer too.
        let declined = format!("tura://pair?error=access_denied&state={state}");
        assert_eq!(deliver(&slot, &declined), LinkOutcome::Returned);

        // A sign-in that waited longer than WAIT is no longer waiting.
        let (late, state) = started();
        late.lock().unwrap().as_mut().unwrap().began = Instant::now()
            .checked_sub(WAIT + Duration::from_secs(1))
            .unwrap();
        let link = format!("tura://pair?code=abc&state={state}");
        assert_eq!(deliver(&late, &link), LinkOutcome::NoSignIn);
        assert_eq!(kept(&late), None);
    }
}

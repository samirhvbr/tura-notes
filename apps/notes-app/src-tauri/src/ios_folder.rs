//! The iOS folder picker, and the grant that reaches a picked folder again
//! (ADR-115, `docs/IOS-0.4.md`).
//!
//! iOS hands an application a folder outside its sandbox only through the
//! system picker, and only as a security-scoped URL: the folder can be read
//! while the application holds the access the URL grants, and its path alone
//! opens nothing after a restart. What reaches the folder again is a bookmark,
//! opaque bytes the system resolves back into the folder, also after it was
//! renamed or moved. The core keeps them in the workspace index.
//!
//! This module only talks to the platform: present the picker, make and
//! resolve a bookmark, start and stop access. What an answer means for the
//! remembered workspace (renew it, follow the folder, keep the entry and ask
//! again) is decided in `notes-core`, where it is tested without a device.
//!
//! Written with `objc2` rather than as a Swift plugin, so the CI's iOS job
//! type-checks it on every full plan (`cargo check`, which links nothing).

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::sync::{mpsc, Mutex, MutexGuard};

use notes_core::BookmarkResolution;
use objc2::rc::Retained;
use objc2::runtime::{Bool, ProtocolObject};
use objc2::{define_class, msg_send, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_foundation::{
    NSArray, NSData, NSObject, NSObjectProtocol, NSURLBookmarkCreationOptions,
    NSURLBookmarkResolutionOptions, NSURL,
};
use objc2_ui_kit::{UIDocumentPickerDelegate, UIDocumentPickerViewController, UIViewController};
use objc2_uniform_type_identifiers::UTTypeFolder;

/// A folder URL, and whether this process started its security-scoped access.
///
/// A folder inside the sandbox needs no access, and starting it answers
/// `false` there; only a start that answered `true` is stopped.
struct Access {
    url: Retained<NSURL>,
    started: bool,
}

impl Access {
    fn stop(self) {
        if self.started {
            // SAFETY: balances the start that set `started`, once.
            unsafe { self.url.stopAccessingSecurityScopedResource() };
        }
    }
}

/// The access held for the open workspace.
static HELD: Mutex<Option<Access>> = Mutex::new(None);
/// Access started for a workspace the core has not opened yet.
static PENDING: Mutex<Option<Access>> = Mutex::new(None);
/// The folder last picked, with its grant, until it is opened or discarded.
static PICKED: Mutex<Option<Picked>> = Mutex::new(None);

struct Picked {
    root: PathBuf,
    grant: Vec<u8>,
    access: Access,
}

fn lock<T>(slot: &'static Mutex<T>) -> MutexGuard<'static, T> {
    // A panic elsewhere while holding a slot leaves the access as it was,
    // which is still the truth about what was started.
    slot.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Start access to `url`. A folder with no path is let go at once.
fn start(url: Retained<NSURL>) -> Option<(PathBuf, Access)> {
    // SAFETY: a start, balanced by `Access::stop` whichever way this ends.
    let started = unsafe { url.startAccessingSecurityScopedResource() };
    let path = url.path().map(|p| PathBuf::from(p.to_string()));
    let access = Access { url, started };
    match path {
        Some(path) => Some((path, access)),
        None => {
            access.stop();
            None
        }
    }
}

/// A bookmark for a folder whose access has been started.
fn bookmark(url: &NSURL) -> Result<Vec<u8>, String> {
    url.bookmarkDataWithOptions_includingResourceValuesForKeys_relativeToURL_error(
        NSURLBookmarkCreationOptions(0),
        None,
        None,
    )
    .map(|data| data.to_vec())
    .map_err(|e| e.localizedDescription().to_string())
}

/// Present the system folder picker over the main window and wait for the
/// user. `Ok(None)` when they cancel. A folder picked waits, with its access
/// started and its bookmark made, for [`take_picked`]; nothing is opened here,
/// so the caller can leave the current workspace first, or not at all.
pub async fn pick(window: tauri::WebviewWindow) -> Result<Option<PathBuf>, String> {
    let (reply, answer) = mpsc::channel::<Option<Retained<NSURL>>>();
    window
        .with_webview(move |webview| {
            let Some(mtm) = MainThreadMarker::new() else {
                let _ = reply.send(None);
                return;
            };
            let controller = webview.view_controller().cast::<UIViewController>();
            // SAFETY: Tauri hands over the view controller of the live webview,
            // on the main thread, for the duration of this closure.
            match unsafe { controller.as_ref() } {
                Some(controller) => present(mtm, controller, reply),
                None => {
                    let _ = reply.send(None);
                }
            }
        })
        .map_err(|e| e.to_string())?;
    // A sender dropped without an answer (the window went away, or a newer
    // picker replaced this one) reads as a cancel.
    let picked = tauri::async_runtime::spawn_blocking(move || answer.recv().ok().flatten())
        .await
        .map_err(|e| e.to_string())?;
    let Some(url) = picked else {
        return Ok(None);
    };
    let (root, access) = start(url).ok_or("the folder has no path")?;
    let grant = match bookmark(&access.url) {
        Ok(grant) => grant,
        Err(e) => {
            access.stop();
            return Err(e);
        }
    };
    let earlier = lock(&PICKED).replace(Picked {
        root: root.clone(),
        grant,
        access,
    });
    if let Some(earlier) = earlier {
        earlier.access.stop();
    }
    Ok(Some(root))
}

/// The grant of the folder last picked, if that folder is `root`; its access
/// becomes pending until [`settle`]. Anything else picked is let go.
pub fn take_picked(root: &std::path::Path) -> Option<Vec<u8>> {
    let picked = lock(&PICKED).take()?;
    if picked.root != root {
        picked.access.stop();
        return None;
    }
    if let Some(earlier) = lock(&PENDING).replace(picked.access) {
        earlier.stop();
    }
    Some(picked.grant)
}

/// A folder was picked and will not be opened: the current workspace could
/// not be left. Its access is let go.
pub fn discard_picked() {
    if let Some(picked) = lock(&PICKED).take() {
        picked.access.stop();
    }
}

thread_local! {
    /// The picker holds its delegate weakly; this keeps the delegate of the
    /// last picker alive until the next one replaces it.
    static DELEGATE: RefCell<Option<Retained<PickerDelegate>>> = const { RefCell::new(None) };
}

fn present(
    mtm: MainThreadMarker,
    over: &UIViewController,
    reply: mpsc::Sender<Option<Retained<NSURL>>>,
) {
    let delegate = PickerDelegate::new(mtm, reply);
    // SAFETY: a constant the framework defines, read once it is loaded.
    let folder = unsafe { UTTypeFolder };
    let types = NSArray::from_slice(&[folder]);
    let picker = UIDocumentPickerViewController::initForOpeningContentTypes(
        UIDocumentPickerViewController::alloc(mtm),
        &types,
    );
    picker.setAllowsMultipleSelection(false);
    picker.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    over.presentViewController_animated_completion(&picker, true, None);
    DELEGATE.with(|kept| *kept.borrow_mut() = Some(delegate));
}

struct PickerIvars {
    reply: Cell<Option<mpsc::Sender<Option<Retained<NSURL>>>>>,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and this class does
    // not implement `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "TuraFolderPickerDelegate"]
    #[ivars = PickerIvars]
    struct PickerDelegate;

    unsafe impl NSObjectProtocol for PickerDelegate {}

    unsafe impl UIDocumentPickerDelegate for PickerDelegate {
        #[unsafe(method(documentPicker:didPickDocumentsAtURLs:))]
        fn did_pick(&self, _picker: &UIDocumentPickerViewController, urls: &NSArray<NSURL>) {
            self.answer(urls.firstObject());
        }

        #[unsafe(method(documentPickerWasCancelled:))]
        fn cancelled(&self, _picker: &UIDocumentPickerViewController) {
            self.answer(None);
        }
    }
);

impl PickerDelegate {
    fn new(mtm: MainThreadMarker, reply: mpsc::Sender<Option<Retained<NSURL>>>) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(PickerIvars {
            reply: Cell::new(Some(reply)),
        });
        // SAFETY: NSObject's designated initializer.
        unsafe { msg_send![super(this), init] }
    }

    fn answer(&self, url: Option<Retained<NSURL>>) {
        if let Some(reply) = self.ivars().reply.take() {
            let _ = reply.send(url);
        }
    }
}

/// Resolve a grant the index keeps, and start access to the folder it names,
/// pending until [`settle`]. What the answer means is the core's to decide.
pub fn resolve(grant: &[u8]) -> BookmarkResolution {
    let data = NSData::with_bytes(grant);
    let mut stale = Bool::NO;
    // SAFETY: `stale` is a valid pointer for the duration of the call.
    let resolved = unsafe {
        NSURL::URLByResolvingBookmarkData_options_relativeToURL_bookmarkDataIsStale_error(
            &data,
            NSURLBookmarkResolutionOptions(0),
            None,
            &mut stale,
        )
    };
    let Ok(url) = resolved else {
        return BookmarkResolution::Unresolvable;
    };
    let Some((root, access)) = start(url) else {
        return BookmarkResolution::Unresolvable;
    };
    // The system says a stale bookmark still resolves, but should be made
    // again while the folder is reachable. Failing that, the old one is kept.
    let renewed = if stale.as_bool() {
        bookmark(&access.url).ok()
    } else {
        None
    };
    if let Some(earlier) = lock(&PENDING).replace(access) {
        earlier.stop();
    }
    BookmarkResolution::Resolved { root, renewed }
}

/// The core answered an attempt to open a workspace. Opened: the pending
/// access, if any, becomes the held one, and the one held before is let go.
/// Not opened: the pending access is let go, and the open workspace keeps its.
pub fn settle(opened: bool) {
    let pending = lock(&PENDING).take();
    if !opened {
        if let Some(pending) = pending {
            pending.stop();
        }
        return;
    }
    let before = std::mem::replace(&mut *lock(&HELD), pending);
    if let Some(before) = before {
        before.stop();
    }
}

/// The workspace closed: let go of the access held for it.
pub fn release() {
    if let Some(held) = lock(&HELD).take() {
        held.stop();
    }
}

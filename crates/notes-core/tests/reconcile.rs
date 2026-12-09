//! Reconciliation and identity correlation — `ARCHITECTURE.md` §8 and §9, and
//! the 0.1b acceptance criteria that depend on them.
//!
//! Every test here drives the reconciler directly with a set of hints, exactly
//! as the shell does with what the watcher reported. The watcher itself is
//! exercised with real on-disk writes as well as through the desktop tick.

use std::collections::BTreeSet;
use std::time::Duration;

use notes_core::{ChangeKind, ConflictKind, CoreEvent, WorkspaceService};
use notes_model::{NoteId, RelPath};

struct Fixture {
    _data: tempfile::TempDir,
    work: tempfile::TempDir,
    svc: WorkspaceService,
}

fn rel(s: &str) -> RelPath {
    RelPath::parse(s).unwrap()
}

fn setup() -> Fixture {
    let data = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    std::fs::write(work.path().join("nota.md"), b"# nota\n").unwrap();
    std::fs::write(work.path().join("outra.md"), b"# outra\n").unwrap();
    std::fs::create_dir(work.path().join("sub")).unwrap();
    let mut svc = WorkspaceService::with_data_dir(data.path()).unwrap();
    svc.open_workspace(work.path()).unwrap();
    Fixture {
        _data: data,
        work,
        svc,
    }
}

#[test]
fn a_removed_editor_note_can_still_save_a_late_edit_as_a_draft_and_copy() {
    let mut f = setup();
    let path = rel("nota.md");
    let note = f.svc.open_note(&path).unwrap();
    std::fs::remove_file(f.work.path().join(path.as_str())).unwrap();

    let result = f
        .svc
        .reconcile_all_for_editor(&[], Some(note.note_id))
        .unwrap();
    assert_eq!(
        result.events,
        vec![CoreEvent::FsChanged {
            path: path.clone(),
            kind: ChangeKind::Removed,
            note_id: Some(note.note_id),
        }]
    );

    let text = "typed while the reconciliation was in flight";
    let draft = f
        .svc
        .write_draft(
            note.note_id,
            text,
            1,
            &note.base_rev,
            notes_core::DraftReason::Conflict,
        )
        .unwrap();
    assert_eq!(draft.path, path);
    assert_eq!(f.svc.list_drafts().unwrap().len(), 1);
    f.svc
        .reconcile_all_for_editor(&[note.note_id], Some(note.note_id))
        .unwrap();
    let copy = f
        .svc
        .resolve_conflict(
            note.note_id,
            text,
            &note.base_rev,
            notes_core::ConflictChoice::SaveAsCopy,
        )
        .unwrap();
    assert_ne!(copy.note_id, note.note_id);
    assert_eq!(copy.text, text);
    assert!(!f.work.path().join(path.as_str()).exists());
    assert!(f.svc.list_drafts().unwrap().is_empty());
}

#[test]
fn a_replacement_after_confirming_removal_gets_a_new_identity_before_the_next_scan() {
    let mut f = setup();
    let path = rel("nota.md");
    let note = f.svc.open_note(&path).unwrap();
    std::fs::remove_file(f.work.path().join(path.as_str())).unwrap();
    f.svc
        .reconcile_all_for_editor(&[], Some(note.note_id))
        .unwrap();
    f.svc.close_note(note.note_id).unwrap();
    std::fs::write(f.work.path().join(path.as_str()), "unrelated replacement").unwrap();
    let replacement = f.svc.open_note(&path).unwrap();
    assert_ne!(replacement.note_id, note.note_id);
    assert!(matches!(
        f.svc.write_draft(
            note.note_id,
            "late",
            1,
            &note.base_rev,
            notes_core::DraftReason::Conflict
        ),
        Err(notes_model::CoreError::NotFound { .. })
    ));
    assert_eq!(replacement.text, "unrelated replacement");
}

#[test]
fn a_delayed_close_does_not_forget_a_reopened_record_or_its_draft() {
    let mut f = setup();
    let path = rel("nota.md");
    let note = f.svc.open_note(&path).unwrap();
    std::fs::remove_file(f.work.path().join(path.as_str())).unwrap();
    f.svc
        .reconcile_all_for_editor(&[], Some(note.note_id))
        .unwrap();
    std::fs::write(f.work.path().join(path.as_str()), "restored").unwrap();
    let reopened = f.svc.open_note(&path).unwrap();
    // The old close arrives after a second removal of the reopened file.
    std::fs::remove_file(f.work.path().join(path.as_str())).unwrap();
    f.svc.close_note(note.note_id).unwrap();
    f.svc
        .write_draft(
            reopened.note_id,
            "new edits",
            1,
            &reopened.base_rev,
            notes_core::DraftReason::Conflict,
        )
        .unwrap();
    assert_eq!(f.svc.list_drafts().unwrap()[0].note_id, reopened.note_id);
}

#[test]
fn confirming_removal_keeps_an_existing_draft_recoverable() {
    let mut f = setup();
    let path = rel("nota.md");
    let note = f.svc.open_note(&path).unwrap();
    std::fs::remove_file(f.work.path().join(path.as_str())).unwrap();
    f.svc
        .reconcile_all_for_editor(&[], Some(note.note_id))
        .unwrap();
    let text = "the last draft";
    f.svc
        .write_draft(
            note.note_id,
            text,
            1,
            &note.base_rev,
            notes_core::DraftReason::Conflict,
        )
        .unwrap();
    f.svc.close_note(note.note_id).unwrap();
    assert_eq!(f.svc.list_drafts().unwrap()[0].note_id, note.note_id);
    let copy = f
        .svc
        .resolve_conflict(
            note.note_id,
            text,
            &note.base_rev,
            notes_core::ConflictChoice::SaveAsCopy,
        )
        .unwrap();
    assert_eq!(copy.text, text);
    assert!(!f.work.path().join(path.as_str()).exists());
}

/// A full scan — what a window regaining focus triggers.
fn scan(f: &mut Fixture, dirty: &[NoteId]) -> Vec<CoreEvent> {
    f.svc.reconcile(&BTreeSet::new(), dirty).unwrap().events
}

fn hint(f: &mut Fixture, paths: &[&str], dirty: &[NoteId]) -> Vec<CoreEvent> {
    let set: BTreeSet<RelPath> = paths.iter().map(|p| rel(p)).collect();
    f.svc.reconcile(&set, dirty).unwrap().events
}

/// `mtime` has a resolution, and two writes in the same nanosecond would make
/// the cheap check pass when the content had changed. Real editors are slower
/// than this loop.
fn write(f: &Fixture, name: &str, body: &str) {
    std::thread::sleep(Duration::from_millis(5));
    std::fs::write(f.work.path().join(name), body.as_bytes()).unwrap();
}

// ---------------------------------------------------------------------------
// "Disco mudou, buffer limpo → recarrega" (scope §12)
// ---------------------------------------------------------------------------

#[test]
fn an_external_change_to_a_clean_buffer_is_a_reload_not_a_conflict() {
    let mut f = setup();
    let id = f.svc.open_note(&rel("nota.md")).unwrap().note_id;
    write(&f, "nota.md", "# mudou por fora\n");

    let events = hint(&mut f, &["nota.md"], &[]);
    assert_eq!(
        events,
        vec![CoreEvent::FsChanged {
            path: rel("nota.md"),
            kind: ChangeKind::Modified,
            note_id: Some(id),
        }]
    );
    // The registry learned the new bytes, so a second tick says nothing.
    assert!(hint(&mut f, &["nota.md"], &[]).is_empty());
}

// ---------------------------------------------------------------------------
// "Disco mudou, buffer sujo → suspende autosave, aba em conflito"
// ---------------------------------------------------------------------------

#[test]
fn an_external_change_under_a_dirty_buffer_suspends_autosave() {
    let mut f = setup();
    let id = f.svc.open_note(&rel("nota.md")).unwrap().note_id;
    write(&f, "nota.md", "# eles escreveram\n");

    let events = hint(&mut f, &["nota.md"], &[id]);
    assert_eq!(
        events,
        vec![CoreEvent::NoteConflict {
            note_id: id,
            kind: ConflictKind::Modified,
        }]
    );
    assert!(f.svc.is_suspended(id), "autosave must be suspended");
    assert_eq!(
        std::fs::read_to_string(f.work.path().join("nota.md")).unwrap(),
        "# eles escreveram\n",
        "reconciliation never writes"
    );
}

/// "Arquivo removido externamente com edição local → preserva buffer, oferece
/// recuperar; não recria o path sozinho."
#[test]
fn a_removal_under_a_dirty_buffer_keeps_the_note_in_the_registry() {
    let mut f = setup();
    let id = f.svc.open_note(&rel("nota.md")).unwrap().note_id;
    std::fs::remove_file(f.work.path().join("nota.md")).unwrap();

    let events = scan(&mut f, &[id]);
    assert_eq!(
        events,
        vec![CoreEvent::NoteConflict {
            note_id: id,
            kind: ConflictKind::Removed,
        }]
    );
    assert!(f.svc.is_suspended(id));
    assert!(
        !f.work.path().join("nota.md").exists(),
        "the application never recreates a path on its own"
    );
    // The record survives, because the buffer still needs an identity to be
    // resolved against.
    assert!(f.svc.reload_note(id).is_err());
}

#[test]
fn a_removal_with_no_buffer_at_risk_is_reported_and_forgotten() {
    let mut f = setup();
    let id = f.svc.open_note(&rel("nota.md")).unwrap().note_id;
    std::fs::remove_file(f.work.path().join("nota.md")).unwrap();

    let events = scan(&mut f, &[]);
    assert_eq!(
        events,
        vec![CoreEvent::FsChanged {
            path: rel("nota.md"),
            kind: ChangeKind::Removed,
            note_id: Some(id),
        }]
    );
}

// ---------------------------------------------------------------------------
// The self-write filter
// ---------------------------------------------------------------------------

/// The application's own save must not come back as news. Without this, every
/// autosave would look like an external change one tick later.
#[test]
fn our_own_save_is_not_reported_as_an_external_change() {
    let mut f = setup();
    let opened = f.svc.open_note(&rel("nota.md")).unwrap();
    std::thread::sleep(Duration::from_millis(5));
    f.svc
        .save_note(opened.note_id, "# eu escrevi\n", 1, &opened.base_rev)
        .unwrap();

    assert!(
        hint(&mut f, &["nota.md"], &[opened.note_id]).is_empty(),
        "the application watching itself work is not news"
    );
}

/// …and the expectation is consumed on its first match, so **an external write
/// of the same bytes right afterwards is still seen** (`ARCHITECTURE.md` §8).
#[test]
fn an_external_write_after_ours_is_seen_rather_than_swallowed() {
    let mut f = setup();
    let opened = f.svc.open_note(&rel("nota.md")).unwrap();
    std::thread::sleep(Duration::from_millis(5));
    f.svc
        .save_note(opened.note_id, "# eu escrevi\n", 1, &opened.base_rev)
        .unwrap();
    // Consume the expectation with our own event…
    hint(&mut f, &["nota.md"], &[]);
    // …then someone else writes something different.
    write(&f, "nota.md", "# eles escreveram\n");

    let events = hint(&mut f, &["nota.md"], &[opened.note_id]);
    assert_eq!(
        events,
        vec![CoreEvent::NoteConflict {
            note_id: opened.note_id,
            kind: ConflictKind::Modified,
        }]
    );
}

// ---------------------------------------------------------------------------
// Identity correlation (§9), and the acceptance criterion built on it
// ---------------------------------------------------------------------------

/// "rename externo não ambíguo reconecta". On a filesystem with native ids this
/// is rule 1; the hash is the fallback.
#[test]
fn an_unambiguous_external_rename_reconnects_the_same_note() {
    let mut f = setup();
    let id = f.svc.open_note(&rel("nota.md")).unwrap().note_id;
    std::fs::rename(
        f.work.path().join("nota.md"),
        f.work.path().join("sub/renomeada.md"),
    )
    .unwrap();

    let events = scan(&mut f, &[]);
    assert_eq!(
        events,
        vec![CoreEvent::NoteMoved {
            note_id: id,
            from: rel("nota.md"),
            to: rel("sub/renomeada.md"),
        }]
    );
    assert_eq!(
        f.svc.reload_note(id).unwrap().path,
        rel("sub/renomeada.md"),
        "the tab follows the file rather than resetting"
    );
}

/// "ambíguo gera id novo". Two files with the same content, one vanished note:
/// the hash cannot say which, and §9 says a new identity is cheaper than the
/// wrong one.
#[test]
fn an_ambiguous_external_rename_yields_a_new_identity() {
    let mut f = setup();
    write(&f, "nota.md", "identico\n");
    let id = f.svc.open_note(&rel("nota.md")).unwrap().note_id;

    // Two candidates with the same bytes appear, and the original goes.
    std::fs::write(f.work.path().join("sub/a.md"), b"identico\n").unwrap();
    std::fs::write(f.work.path().join("sub/b.md"), b"identico\n").unwrap();
    std::fs::remove_file(f.work.path().join("nota.md")).unwrap();

    let events = scan(&mut f, &[]);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, CoreEvent::NoteMoved { .. })),
        "ambiguity must not guess: {events:?}"
    );
    assert!(events.iter().any(|e| matches!(
        e,
        CoreEvent::FsChanged {
            kind: ChangeKind::Removed,
            note_id: Some(gone),
            ..
        } if *gone == id
    )));
    // Opening one of them gives it an identity of its own.
    assert_ne!(f.svc.open_note(&rel("sub/a.md")).unwrap().note_id, id);
}

/// A zero-byte file is never correlated by hash: every empty file has the same
/// digest, so the signal is no signal at all (§9).
#[test]
fn an_empty_file_is_never_correlated_by_content() {
    let mut f = setup();
    std::fs::write(f.work.path().join("vazia.md"), b"").unwrap();
    let id = f.svc.open_note(&rel("vazia.md")).unwrap().note_id;
    // Keep both files alive until the replacement exists. Otherwise a filesystem
    // may reuse the inode, exercising native identity instead of content matching.
    std::fs::write(f.work.path().join("sub/outra-vazia.md"), b"").unwrap();
    std::fs::remove_file(f.work.path().join("vazia.md")).unwrap();

    let events = scan(&mut f, &[]);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, CoreEvent::NoteMoved { .. })),
        "two empty files are not the same note: {events:?}"
    );
    assert_ne!(
        f.svc.open_note(&rel("sub/outra-vazia.md")).unwrap().note_id,
        id
    );
}

/// A rename **the application performs** never enters correlation at all: the
/// registry was updated directly, so there is nothing vanished to reconnect.
#[test]
fn a_rename_the_app_performed_produces_no_correlation_work() {
    let mut f = setup();
    let id = f.svc.open_note(&rel("nota.md")).unwrap().note_id;
    f.svc.rename_entry(&rel("nota.md"), "renomeada.md").unwrap();

    let events = scan(&mut f, &[]);
    assert!(
        !events.iter().any(|e| matches!(
            e,
            CoreEvent::NoteMoved { .. }
                | CoreEvent::FsChanged {
                    kind: ChangeKind::Removed,
                    ..
                }
        )),
        "{events:?}"
    );
    assert_eq!(f.svc.reload_note(id).unwrap().path, rel("renomeada.md"));
}

// ---------------------------------------------------------------------------
// The rest of §8
// ---------------------------------------------------------------------------

/// A file the watcher just saw appear is news, and it arrives **without an
/// identity**: listing never assigns one (`DECISIONS-0.1a.md` D-09), opening
/// does.
#[test]
fn a_hinted_new_file_is_reported_without_being_given_an_identity() {
    let mut f = setup();
    write(&f, "nova.md", "# nova\n");

    let events = hint(&mut f, &["nova.md"], &[]);
    assert_eq!(
        events,
        vec![CoreEvent::FsChanged {
            path: rel("nova.md"),
            kind: ChangeKind::Created,
            note_id: None,
        }]
    );
    assert!(f.svc.open_note(&rel("nova.md")).is_ok());
}

/// A **full scan** says nothing about files nobody has opened, and that is the
/// point: the registry is lazy, so on a scan every unopened note is "unknown".
/// Announcing them would report the whole workspace as created on every window
/// focus.
#[test]
fn a_full_scan_does_not_announce_every_note_nobody_has_opened() {
    let mut f = setup();
    write(&f, "nova.md", "# nova\n");
    assert!(scan(&mut f, &[]).is_empty());
}

/// A touch that does not change the content updates the registry and says
/// nothing: `touch nota.md` is not an edit.
#[test]
fn a_touch_that_changes_no_bytes_is_not_a_change() {
    let mut f = setup();
    f.svc.open_note(&rel("nota.md")).unwrap();
    write(&f, "nota.md", "# nota\n"); // identical bytes, new mtime

    assert!(hint(&mut f, &["nota.md"], &[]).is_empty());
}

/// An unreachable root is one event, not a thousand removals. Scope §12:
/// *"Raiz/arquivo inacessível → estado indisponível; não infere exclusão."*
#[test]
fn an_unreachable_root_is_reported_as_unavailable_and_deletes_nothing() {
    let mut f = setup();
    let id = f.svc.open_note(&rel("nota.md")).unwrap().note_id;
    std::fs::remove_dir_all(f.work.path()).unwrap();

    let events = scan(&mut f, &[]);
    assert_eq!(events.len(), 1, "{events:?}");
    assert!(matches!(events[0], CoreEvent::WorkspaceUnavailable { .. }));
    // The registry is untouched: the notes are not gone, the folder is.
    assert!(f.svc.reload_note(id).is_err());
}

/// Ignored entries never reach reconciliation, so a `.git/` full of churn does
/// not wake the application up.
#[test]
fn changes_inside_an_ignored_directory_are_not_reported() {
    let mut f = setup();
    std::fs::create_dir(f.work.path().join(".git")).unwrap();
    std::fs::write(f.work.path().join(".git/index"), b"x").unwrap();
    std::fs::write(f.work.path().join(".git/nota.md"), b"# nao conta\n").unwrap();

    let events = scan(&mut f, &[]);
    assert!(events.is_empty(), "{events:?}");
}

/// The budget is a promise that a tick ends. Past it, work is queued rather
/// than done, and the caller is told there is more.
#[test]
fn the_hash_budget_defers_work_instead_of_blocking() {
    let mut f = setup();
    let mut ids = Vec::new();
    for i in 0..60 {
        let name = format!("n{i:03}.md");
        std::fs::write(f.work.path().join(&name), format!("# {i}\n")).unwrap();
        ids.push(f.svc.open_note(&rel(&name)).unwrap().note_id);
    }
    std::thread::sleep(Duration::from_millis(5));
    for i in 0..60 {
        std::fs::write(
            f.work.path().join(format!("n{i:03}.md")),
            format!("# mudou {i}\n"),
        )
        .unwrap();
    }

    let first = f.svc.reconcile(&BTreeSet::new(), &[]).unwrap();
    assert!(first.queued > 0, "the rest must be queued, not dropped");
    assert!(first.events.len() <= 50, "{}", first.events.len());

    // The next tick picks up what was deferred, and eventually there is nothing
    // left — a queue that never drains is a queue that lost the work.
    let mut seen = first.events.len();
    for _ in 0..5 {
        let next = f.svc.reconcile(&BTreeSet::new(), &[]).unwrap();
        seen += next.events.len();
        if next.queued == 0 {
            break;
        }
    }
    assert_eq!(seen, 60, "every change must be reported exactly once");
}

// ---------------------------------------------------------------------------
// The watcher itself
// ---------------------------------------------------------------------------

/// Start the watcher and wait until the platform handle actually exists.
///
/// `start_watch` returns before that now: establishing the handle costs ~270 ms
/// on macOS and moved onto the watcher's own thread so it stops holding the
/// service mutex (ADR-078). A change made inside that window is not seen by the
/// watcher. The full scan and the macOS displayed-note check run independently.
///
/// Returns the reason when this machine cannot watch at all, which is a machine
/// fact and an honest skip.
fn watching(f: &mut Fixture) -> Option<String> {
    f.svc.start_watch().unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while f.svc.watch_status().walking && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    let status = f.svc.watch_status();
    assert!(!status.walking, "watch startup did not finish");
    status.degraded
}

/// Verify the raw subtree watch independently of any open note. FSEvents
/// can batch several writes before reporting the path.
#[test]
fn the_native_watcher_reports_a_changed_file() {
    let mut f = setup();
    if let Some(reason) = watching(&mut f) {
        eprintln!("skipped: this machine cannot watch — {reason}");
        return;
    }

    let path = rel("nota.md");
    let timeout = if cfg!(target_os = "macos") {
        Duration::from_secs(20)
    } else {
        Duration::from_millis(900)
    };
    let deadline = std::time::Instant::now() + timeout;
    for edit in 1.. {
        assert!(
            std::time::Instant::now() < deadline,
            "no native event for {path}"
        );
        write(&f, path.as_str(), &format!("# external edit {edit}\n"));
        // Keep producing real changes on macOS if the first write was coalesced.
        // Other backends still have to deliver the original write within 900 ms.
        let until = if cfg!(target_os = "macos") {
            deadline.min(std::time::Instant::now() + Duration::from_millis(650))
        } else {
            deadline
        };
        while std::time::Instant::now() < until {
            let remaining = until.saturating_duration_since(std::time::Instant::now());
            if f.svc.wait_for_change(remaining).contains(&path) {
                return;
            }
        }
    }
}

/// Acceptance 0.1b: an edit on disk reaches the open note in under one second,
/// using the same 300 ms tick and displayed note ID as the desktop application.
#[test]
fn the_desktop_tick_reconciles_an_edit_to_the_displayed_note_within_one_second() {
    let mut f = setup();
    let path = rel("nota.md");
    let id = f.svc.open_note(&path).unwrap().note_id;
    if let Some(reason) = watching(&mut f) {
        if !cfg!(target_os = "macos") {
            eprintln!("skipped: this machine cannot watch — {reason}");
            return;
        }
    }
    let wanted = CoreEvent::FsChanged {
        path,
        kind: ChangeKind::Modified,
        note_id: Some(id),
    };
    let started = std::time::Instant::now();
    write(&f, "nota.md", "# another editor\n");
    loop {
        std::thread::sleep(Duration::from_millis(300));
        let tick = f.svc.tick_for_editor(&[], Some(id), true).unwrap();
        assert!(
            started.elapsed() < Duration::from_secs(1),
            "late or missing: {wanted:?}"
        );
        if tick.events.contains(&wanted) {
            break;
        }
    }
}

/// Leave the native watch unstarted so these events cannot be supplied by a
/// conveniently timed FSEvents batch.
#[cfg(target_os = "macos")]
#[test]
fn only_the_displayed_note_is_sampled_and_a_dirty_conflict_is_not_repeated() {
    let mut f = setup();
    let id = f.svc.open_note(&rel("nota.md")).unwrap().note_id;
    let other = f.svc.open_note(&rel("outra.md")).unwrap().note_id;
    write(&f, "nota.md", "# external edit\n");
    for (open, visible) in [(None, false), (Some(id), false), (Some(other), true)] {
        assert!(f
            .svc
            .tick_for_editor(&[id], open, visible)
            .unwrap()
            .events
            .is_empty());
    }
    assert_eq!(
        f.svc.tick_for_editor(&[id], Some(id), true).unwrap().events,
        vec![CoreEvent::NoteConflict {
            note_id: id,
            kind: ConflictKind::Modified
        }]
    );
    assert!(f
        .svc
        .tick_for_editor(&[id], Some(id), true)
        .unwrap()
        .events
        .is_empty());
}

#[cfg(target_os = "macos")]
#[test]
fn the_displayed_note_follows_atomic_replacement_and_rename_without_a_native_batch() {
    let mut f = setup();
    let path = rel("nota.md");
    let id = f.svc.open_note(&path).unwrap().note_id;
    let original = f.work.path().join(path.as_str());
    let modified = std::fs::metadata(&original).unwrap().modified().unwrap();
    let replacement = f.work.path().join("replacement");
    std::fs::write(&replacement, b"# edit\n").unwrap(); // same size as the original
    std::fs::File::open(&replacement)
        .unwrap()
        .set_modified(modified)
        .unwrap();
    std::fs::rename(replacement, &original).unwrap();
    assert_eq!(
        f.svc.tick_for_editor(&[], Some(id), true).unwrap().events,
        vec![CoreEvent::FsChanged {
            path: path.clone(),
            kind: ChangeKind::Modified,
            note_id: Some(id)
        }]
    );
    let moved = rel("renamed.md");
    std::fs::rename(original, f.work.path().join(moved.as_str())).unwrap();
    assert_eq!(
        f.svc.tick_for_editor(&[], Some(id), true).unwrap().events,
        vec![CoreEvent::NoteMoved {
            note_id: id,
            from: path,
            to: moved.clone()
        }]
    );
    write(&f, moved.as_str(), "# changed after rename\n");
    assert_eq!(
        f.svc.tick_for_editor(&[], Some(id), true).unwrap().events,
        vec![CoreEvent::FsChanged {
            path: moved,
            kind: ChangeKind::Modified,
            note_id: Some(id)
        }]
    );
}

/// Our own temporary files never reach the reconciler, so an autosave does not
/// look like two changes.
#[test]
fn the_watcher_never_reports_our_own_temporary_files() {
    let mut f = setup();
    let opened = f.svc.open_note(&rel("nota.md")).unwrap();
    if watching(&mut f).is_some() {
        eprintln!("skipped: this machine cannot watch");
        return;
    }
    std::thread::sleep(Duration::from_millis(5));
    f.svc
        .save_note(opened.note_id, "# eu escrevi\n", 1, &opened.base_rev)
        .unwrap();

    let paths = f.svc.wait_for_change(Duration::from_millis(900));
    assert!(
        paths.iter().all(|p| !p.file_name().ends_with(".tmp")),
        "{paths:?}"
    );
}

/// Running out of the hash budget is not the same answer as finding no match,
/// and it used to produce the same one.
///
/// Rule 2 `break`s when the budget is spent, leaving `matches` empty; empty
/// falls through to "Rule 3, by omission", which **removes the record**. A move
/// the filesystem performed as copy+delete — a cloud client, a cross-volume
/// move, a backup restore, or Windows answering `native_id: None` on a volume
/// with no file index — then arrives as a brand new note with a brand new
/// `NoteId`, its revision chain detached from the server's history, while the
/// old record waits for a deletion nobody asked for. ADR-005 exists to prevent
/// exactly that.
///
/// The budget is spent per same-size candidate **per vanished note**, so
/// reorganising a few dozen notes at once exhausts it with nothing modified.
#[test]
fn a_move_that_exhausts_the_hash_budget_keeps_its_identity_and_asks_for_another_pass() {
    let data = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();

    // Same size, distinct content: every one is a hash candidate for every
    // other, so the budget is spent on candidates rather than on matches.
    const N: usize = 30;
    for i in 0..N {
        std::fs::write(
            work.path().join(format!("n{i:02}.md")),
            format!("# {i:03}\n"),
        )
        .unwrap();
    }
    std::fs::create_dir(work.path().join("sub")).unwrap();

    let mut svc = WorkspaceService::with_data_dir(data.path()).unwrap();
    svc.open_workspace(work.path()).unwrap();

    // Give every note an identity, then record them.
    let mut ids = Vec::new();
    for i in 0..N {
        let path = rel(&format!("n{i:02}.md"));
        ids.push((path.clone(), svc.open_note(&path).unwrap().note_id));
    }

    // Move them all at once, as a copy+delete rather than a rename: the shape
    // a sync client or a cross-volume move produces.
    //
    // **Every copy before any delete.** Interleaving them — copy one, delete
    // one — lets ext4 hand the next copy the inode the last delete just freed,
    // and Rule 1 matches on the inode alone. That is a real defect of its own
    // (R6-43: identities swap between notes), and it is what failed this test
    // on the CI's ext4 runners while it passed on btrfs here, where inode
    // numbers are not recycled. Keeping the two apart is what lets this test
    // measure the budget and nothing else.
    for (path, _) in &ids {
        let from = work.path().join(path.as_str());
        let to = work.path().join("sub").join(path.as_str());
        std::fs::write(&to, std::fs::read(&from).unwrap()).unwrap();
    }
    for (path, _) in &ids {
        std::fs::remove_file(work.path().join(path.as_str())).unwrap();
    }

    // Drain, exactly as `sync::inventory_using` does. The loop was written to
    // wait for a queue correlation never wrote to.
    let mut passes = 0;
    loop {
        let r = svc.reconcile(&BTreeSet::new(), &[]).unwrap();
        passes += 1;
        assert!(passes < 50, "correlation must converge, not spin");
        if r.queued == 0 {
            break;
        }
    }

    // Identity survived the move for every note: the id the note had before is
    // the id the moved file has now.
    for (path, id) in &ids {
        let moved = rel(&format!("sub/{}", path.as_str()));
        assert_eq!(
            svc.open_note(&moved).unwrap().note_id,
            *id,
            "{path:?} kept its identity across a copy+delete move"
        );
    }
}

/// A note created outside the application reaches `Ctrl+P` without anyone
/// having typed in the app first.
///
/// `Created` is suppressed on a full scan by design, and both invalidations sat
/// behind `if !events.is_empty()` — so on a workspace with no watch (a network
/// mount, an exhausted inotify table, the SAF backend of 0.4) the quick-open
/// list kept answering from the walk taken when the workspace was opened. Worse
/// than missing the note: `building` was false, so the palette reported a
/// complete list.
///
/// ADR-032 is ACTIVE and requires the drop on "any reconciliation tick";
/// ADR-034 amends it with one qualification, that a walk still running is not
/// restarted. The `!events.is_empty()` guard was a second one no ADR records.
#[test]
fn a_note_created_outside_the_app_is_findable_after_a_full_scan() {
    let mut f = setup();

    // Build the quick-open list, as the first Ctrl+P does. It is built in the
    // background (ADR-034), so the first call answers from a partial one.
    let before = settled_quick_open(&f.svc, "nota");
    assert!(
        before.matches.iter().any(|h| h.path.as_str() == "nota.md"),
        "the fixture note is there to begin with: {before:?}"
    );

    // Another program writes a note. No hint reaches us: nothing is watching.
    std::fs::write(f.work.path().join("de-fora.md"), b"# de fora\n").unwrap();

    // The five-second poll the frontend runs: a full scan, no hints.
    let r = f.svc.reconcile(&BTreeSet::new(), &[]).unwrap();
    assert!(
        r.events.is_empty(),
        "a full scan deliberately does not announce Created: {:?}",
        r.events
    );

    let after = settled_quick_open(&f.svc, "de-fora");
    assert!(
        after
            .matches
            .iter()
            .any(|h| h.path.as_str() == "de-fora.md"),
        "the cache must have been dropped even though nothing was announced: {after:?}"
    );
}

/// R6-43, reproduced the way CI found it: a move done **file by file** — copy
/// one, delete it, copy the next — which on ext4 hands each copy the inode the
/// previous delete just freed. Rule 1 matched on the native id alone, so each
/// note's identity moved onto its neighbour's content, and nothing signalled it.
///
/// This passes on btrfs and tmpfs whether or not the fix is there, because
/// neither recycles inode numbers; the CI's ext4 runners are where it is a
/// real test, and `1.7.17`'s run is its red-before (`n00.md` took another
/// note's `NoteId`).
#[test]
fn a_move_done_file_by_file_keeps_every_identity_on_its_own_content() {
    let data = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    const N: usize = 30;
    for i in 0..N {
        std::fs::write(
            work.path().join(format!("n{i:02}.md")),
            format!("# {i:03}\n"),
        )
        .unwrap();
    }
    std::fs::create_dir(work.path().join("sub")).unwrap();

    let mut svc = WorkspaceService::with_data_dir(data.path()).unwrap();
    svc.open_workspace(work.path()).unwrap();
    let mut ids = Vec::new();
    for i in 0..N {
        let path = rel(&format!("n{i:02}.md"));
        ids.push((path.clone(), svc.open_note(&path).unwrap().note_id));
    }

    // Interleaved, on purpose: the order that recycles inodes.
    for (path, _) in &ids {
        let from = work.path().join(path.as_str());
        let to = work.path().join("sub").join(path.as_str());
        std::fs::write(&to, std::fs::read(&from).unwrap()).unwrap();
        std::fs::remove_file(&from).unwrap();
    }

    let mut passes = 0;
    loop {
        let r = svc.reconcile(&BTreeSet::new(), &[]).unwrap();
        passes += 1;
        assert!(passes < 50, "correlation must converge");
        if r.queued == 0 {
            break;
        }
    }

    for (path, id) in &ids {
        let moved = rel(&format!("sub/{}", path.as_str()));
        let opened = svc.open_note(&moved).unwrap();
        assert_eq!(
            opened.note_id, *id,
            "{path:?} must keep its own identity, not inherit a neighbour's"
        );
    }
}

/// The guard only works where the platform reports a birth time. Checked here
/// so that a filesystem or libc that stops reporting it shows up as this
/// failure, rather than as the guard silently doing nothing.
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
#[test]
fn the_platform_reports_a_birth_time_for_the_guard_to_use() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("n.md"), b"x").unwrap();
    let fs = notes_fs::LocalFs::open(dir.path()).unwrap();
    let stat = notes_fs::FileSystem::stat(&fs, &rel("n.md")).unwrap();
    assert!(
        stat.born_ns.is_some(),
        "no birth time from this filesystem: the recycled-inode guard is inert here"
    );
}

fn settled_quick_open(service: &WorkspaceService, query: &str) -> notes_core::search::QuickOpen {
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    loop {
        let answer = service.quick_open(query, 20).unwrap();
        if !answer.building {
            return answer;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "quick-open did not settle"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn quick_open_reflects_an_external_rename_after_a_full_scan() {
    let mut f = setup();
    let before = settled_quick_open(&f.svc, "nota");
    assert!(before.matches.iter().any(|hit| hit.path == rel("nota.md")));
    // This note has never been opened, so there is no registry identity to
    // drive rename correlation. No watcher delivers hints in this fixture.
    std::fs::rename(
        f.work.path().join("nota.md"),
        f.work.path().join("sub/prazo-final.md"),
    )
    .unwrap();
    assert!(f.svc.reconcile_all(&[]).unwrap().events.is_empty());

    let after = settled_quick_open(&f.svc, "prazo-final");
    assert!(
        after
            .matches
            .iter()
            .any(|hit| hit.path == rel("sub/prazo-final.md")),
        "{after:?}"
    );
    let previous = settled_quick_open(&f.svc, "nota");
    assert!(
        !previous
            .matches
            .iter()
            .any(|hit| hit.path == rel("nota.md")),
        "{previous:?}"
    );
}

#[test]
fn unchanged_attachments_do_not_restart_quick_open_after_full_scans() {
    let mut f = setup();
    std::fs::write(f.work.path().join("sub/anexo.pdf"), b"%PDF fake attachment").unwrap();
    let before = settled_quick_open(&f.svc, "nota");
    let walks = f.svc.quick_open_walks().unwrap();
    assert_eq!(before.indexed, 2);

    for _ in 0..3 {
        assert!(f.svc.reconcile_all(&[]).unwrap().events.is_empty());
        let after = settled_quick_open(&f.svc, "nota");
        assert_eq!(after.indexed, before.indexed);
        assert_eq!(f.svc.quick_open_walks().unwrap(), walks);
    }
}

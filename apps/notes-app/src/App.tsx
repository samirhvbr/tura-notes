import { FilePlus2, FolderOpen, Search } from "lucide-react";
import { isSyncLocked } from "./ipc/barrier";
import {Graph,WikiDialog} from "./app/Knowledge";
import { ReferenceReview } from "./app/ReferenceReview";
import { RemoteBrowser } from "./remote/RemoteBrowser";
import { RemoteEditor } from "./remote/RemoteEditor";
import { useRemoteDoc } from "./stores/remoteDoc";
import { WorkspaceBrowser } from "./explorer/WorkspaceBrowser";
import { IndexControls } from "./app/IndexControls";
import { useCallback, useEffect, useRef, useState } from "react";
import { Editor } from "./editor/Editor";
import { StatusBar, errorText } from "./app/StatusBar";
import { ReadOnlyBanner } from "./app/ReadOnlyBanner";
import { MissingNoteDrafts } from "./app/MissingNoteDrafts";
import { Welcome } from "./app/Welcome";
import { Dialog } from "./app/DialogHost";
import { useDesktopClose } from "./app/DesktopClose";
import { Tabs } from "./app/Tabs";
import { Rail } from "./app/Rail";
import { NoteHeader } from "./app/NoteHeader";
import { Divider } from "./app/Divider";
import { WorkspaceMenu } from "./app/WorkspaceMenu";
import { Palette, type Command, type PaletteMode } from "./app/Palette";
import { SettingsPanel } from "./app/Settings";
import { AboutDialog, useAboutMenu } from "./app/About";
import { MarkdownGuideDialog, useMarkdownGuideMenu } from "./app/MarkdownGuide";
import { SearchPanel } from "./search/SearchPanel";
import { AiChat } from "./app/AiChat";
import { PairLinkNotice } from "./app/PairLink";
import { canPrint } from "./app/platform";
import { PrintSheet } from "./print/PrintSheet";
import { printNote, useNoteOnScreen } from "./print/print";
import { useAi } from "./stores/ai";
import { useTabs } from "./stores/tabs";
import { useSettings } from "./stores/settings";
import { askText } from "./app/dialog";
import { Preview } from "./preview/Preview";
import { Compare } from "./conflict/Compare";
import { t } from "./i18n";
import * as ipc from "./ipc";
import { useEditor } from "./stores/editor";
import { useSync } from "./stores/sync";
import { useUi } from "./stores/ui";
import { useWorkspace } from "./stores/workspace";

export default function App() {
  const info = useWorkspace((s) => s.info);
  const noVisibleNotes = useWorkspace((s) =>
    s.listings[ipc.ROOT]?.every((entry) => !entry.is_note && entry.kind !== "Dir"),
  );
  const restore = useWorkspace((s) => s.restore);
  const refresh = useWorkspace((s) => s.refresh);
  const fail = useWorkspace((s) => s.fail);
  const wsError = useWorkspace((s) => s.error);
  const notice = useWorkspace((s) => s.notice);
  const moved = useWorkspace((s) => s.moved);
  const clearNote = useWorkspace((s) => s.clearNote);
  const doc = useEditor((s) => s.doc);
  const save = useEditor((s) => s.save);
  const quitProblem = useDesktopClose();
  const resolveDraft = useEditor((s) => s.resolveDraft);
  const convertEol = useEditor((s) => s.convertEol);
  const setAutosave = useEditor((s) => s.setAutosave);
  const view = useUi((s) => s.view);
  const panel = useUi((s) => s.panel);
  const mainView = useUi((s) => s.mainView);
  const togglePanel = useUi((s) => s.togglePanel);
  const cycleView = useUi((s) => s.cycleView);
  const comparing = useUi((s) => s.comparing);
  const setComparing = useUi((s) => s.setComparing);
  const hydrateUi = useUi((s) => s.hydrate);
  const startSync = useSync((s) => s.start);
  const stopSync = useSync((s) => s.stop);
  const degraded = useSync((s) => s.degraded);
  const watch = useSync((s) => s.watch);
  const [palette, setPalette] = useState<PaletteMode | null>(null);
  const panes = useRef<HTMLDivElement | null>(null);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [aboutOpen, setAboutOpen] = useState(false);
  useAboutMenu(setAboutOpen);
  const [guideOpen, setGuideOpen] = useState(false);
  useMarkdownGuideMenu(setGuideOpen);
  const applySettings = useSettings((s) => s.apply);
  const loadSettings = useSettings((s) => s.load);
  // `t()` reads a module variable, so a screen drawn before the settings load
  // keeps the system language until something redraws it. Subscribing to the
  // chosen language redraws the app once it is known: without this, the
  // welcome screen of a cold start stayed in the phone's language while the
  // settings said Portuguese.
  useSettings((s) => s.settings?.ui.locale);
  const aiOn = useAi((s) => s.overview?.enabled === true);
  // Whether the assistant is on decides if its icon and shortcut exist; Rust
  // answers, and the settings section keeps the answer fresh.
  useEffect(() => {
    void useAi.getState().load();
  }, []);
  const printable = useNoteOnScreen() && canPrint();
  const restoreTabs = useTabs((s) => s.restore);
  const closeActiveTab = useTabs((s) => s.closeActive);
  const resetTabs = useTabs((s) => s.reset);

  useEffect(() => {
    void restore();
    ipc.settingsGet().then((s) => setAutosave(s.files.autosave_ms)).catch(() => {});
  }, [restore, setAutosave]);

  // The session is per workspace, so the view mode is only readable once one is
  // open.
  useEffect(() => {
    if (info) void hydrateUi();
  }, [info, hydrateUi]);

  // The watcher and the reconciliation clocks belong to a workspace, and stop
  // with it.
  useEffect(() => {
    if (!info) return;
    void startSync();
    return () => stopSync();
  }, [info, startSync, stopSync]);

  // Settings before the editor mounts, so it is not built once with defaults
  // and rebuilt a frame later with the real font size.
  useEffect(() => {
    void loadSettings();
  }, [loadSettings]);

  // Tabs belong to a workspace: they are restored when one opens and dropped
  // when it changes. This is half of the 0.1c criterion — the other half is the
  // cursor, which `stores/tabs.ts` hands to the editor after it mounts.
  useEffect(() => {
    if (!info) {
      resetTabs();
      return;
    }
    void restoreTabs();
  }, [info, restoreTabs, resetTabs]);

  // Ctrl/Cmd+S forces a flush; the app never depends on it to save.
  // Ctrl/Cmd+E cycles Source → Preview → Split (scope §9).
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (isSyncLocked()) return;
      if (!(e.ctrlKey || e.metaKey)) return;
      const key = e.key.toLowerCase();
      if (key === "s") {
        e.preventDefault();
        if (useUi.getState().mainView === "remote") void useRemoteDoc.getState().save();
        else void save(true);
      } else if (key === "e") {
        e.preventDefault();
        cycleView();
      } else if (key === "p" && !e.shiftKey) {
        e.preventDefault();
        setPalette("files");
      } else if (key === "p" && e.shiftKey) {
        e.preventDefault();
        setPalette("commands");
      } else if (key === "f" && e.shiftKey) {
        // `Ctrl+F` belongs to CodeMirror's in-file panel (0.1b); the workspace
        // search is the shifted one, exactly as scope §34 lists them.
        e.preventDefault();
        showPanel("search");
      } else if (key === "a" && e.shiftKey) {
        // The assistant's chat, only while the assistant is on: a shortcut for
        // something switched off should do nothing rather than open an empty panel.
        if (useAi.getState().overview?.enabled) {
          e.preventDefault();
          showPanel("ai");
        }
      } else if (key === "w") {
        e.preventDefault();
        void closeActiveTab();
      } else if (key === ",") {
        e.preventDefault();
        setSettingsOpen(true);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [save, cycleView, closeActiveTab]);

  // A note that leaves conflict has nothing left to compare.
  useEffect(() => {
    if (!doc?.conflict && comparing) setComparing(false);
  }, [doc?.conflict, comparing, setComparing]);

  const newNote = useCallback(async () => {
    const name = await askText({
      title: t("tree.newNote"),
      label: t("dialog.name"),
      confirmLabel: t("dialog.create"),
      validate: (v) => (v.trim() ? null : t("dialog.nameRequired")),
    });
    if (!name) return;
    try {
      const e = await ipc.noteCreate(ipc.ROOT, name);
      await refresh(ipc.ROOT);
      await useTabs.getState().openPath(e.path);
    } catch (err) {
      fail(err);
    }
  }, [refresh, fail]);

  const newFolder = useCallback(async () => {
    const name = await askText({
      title: t("tree.newFolder"),
      label: t("dialog.name"),
      confirmLabel: t("dialog.create"),
      validate: (v) => (v.trim() ? null : t("dialog.nameRequired")),
    });
    if (!name) return;
    try {
      await ipc.dirCreate(ipc.ROOT, name);
      await refresh(ipc.ROOT);
    } catch (err) {
      fail(err);
    }
  }, [refresh, fail]);

  // Search moved from a floating panel into the sidebar (§4.1), so "open
  // search" is "show that panel" — and never *toggles* it, because a shortcut
  // that closes what it is asked to open is a shortcut people stop pressing.
  const showPanel = useCallback(
    (p: "files" | "search" | "ai") => {
      if (useUi.getState().panel !== p) togglePanel(p);
    },
    [togglePanel],
  );

  const commands: Command[] = [
    { id: "quick-open", label: "command.quickOpen", hint: "Ctrl+P", run: () => setPalette("files") },
    { id: "search", label: "command.searchWorkspace", hint: "Ctrl+Shift+F", run: () => showPanel("search") },
    ...(aiOn ? [{ id: "ask-ai", label: "command.askAi", hint: "Ctrl+Shift+A", run: () => showPanel("ai") }] : []),
    { id: "new-note", label: "command.newNote", hint: "Ctrl+N", run: newNote },
    { id: "new-folder", label: "command.newFolder", run: newFolder },
    { id: "close-tab", label: "command.closeTab", hint: "Ctrl+W", run: () => void closeActiveTab() },
    { id: "cycle-view", label: "command.cycleView", hint: "Ctrl+E", run: cycleView },
    { id: "save", label: "command.save", hint: "Ctrl+S", run: () => void save(true) },
    // No shortcut: Ctrl/Cmd+P is quick open here.
    ...(printable ? [{ id: "print", label: "command.print", run: printNote }] : []),
    { id: "settings", label: "command.settings", hint: "Ctrl+,", run: () => setSettingsOpen(true) },
    { id: "markdown-guide", label: "command.markdownGuide", run: () => setGuideOpen(true) },
  ];

  // The Help menu is there before a workspace is: About and the Markdown guide
  // have to open from the welcome screen too, and the guide is most needed by
  // the person who has just arrived.
  const quitWarning = (
    <>
      {quitProblem && <div className="banner warn" role="alert">{quitProblem}</div>}
      <PairLinkNotice />
      <PrintSheet />
    </>
  );
  if (!info)
    return (
      <>
        {quitWarning}
        <Welcome />
        {aboutOpen && <AboutDialog onClose={() => setAboutOpen(false)} />}
        {guideOpen && <MarkdownGuideDialog onClose={() => setGuideOpen(false)} />}
      </>
    );

  return (
    <div className="app">
      <div className="body">
        <Rail onSettings={() => setSettingsOpen(true)} />

        {/* The sidebar is one column with three parts: a toolbar that acts on
            the panel, the panel itself, and the workspace selector pinned to
            the bottom. Collapsing it (the rail's active icon) gives the editor
            the whole window. */}
        {/* Dismisses the drawer on a phone; CSS hides it everywhere the
            sidebar is a column and there is nothing behind it to dim. */}
        {panel && (
          <button
            className="scrim"
            aria-label={t("sidebar.close")}
            onClick={() => togglePanel(panel)}
          />
        )}
        {panel && (
          <aside className="side">
            {panel === "remote" ? (
              <RemoteBrowser
                onOpen={(e) =>
                  void useRemoteDoc
                    .getState()
                    .open(e.path)
                    .then(() => useUi.getState().collapseOnNarrow())
                    .catch(fail)
                }
              />
            ) : panel === "ai" ? (
              <AiChat onOpenSettings={() => setSettingsOpen(true)} />
            ) : panel !== "search" ? (
              <>
                <WorkspaceBrowser />
              </>
            ) : (
              <SearchPanel onClose={() => togglePanel("search")} />
            )}
            {/* Where changing workspace lives from 0.1d on. Before it, the only
                route was the Welcome screen — and the Welcome screen is gone
                the moment a folder is open. */}
            <IndexControls key={info.id} workspace={info.id} />
            <WorkspaceMenu />
          </aside>
        )}

        <main className="main">
          {quitWarning}
          {panel === "graph" ? <Graph/> : mainView === "remote" ? <>
          <Tabs onNew={newNote} />
          <RemoteEditor />
          </> : <>
          <Tabs onNew={newNote} />
          <NoteHeader />
          {/* A backend that cannot replace a file atomically is a backend where
              a crash mid-write can leave a truncated note. The contract in
              docs/MOBILE-0.4.md promises the user hears this once, when the
              workspace opens, rather than never — and a promise made only in
              prose is the kind that is kept only in prose. `LocalFs` answers
              true everywhere, so this stays invisible until a SAF tree or
              another backend says otherwise. */}
          {info && !info.caps.atomic_replace && (
            <div className="banner warn">
              <strong>{t("caps.notAtomic.title")}</strong>
              <span>{t("caps.notAtomic.body")}</span>
            </div>
          )}
          <MissingNoteDrafts key={info.id} workspace={info} />
          {doc?.draft && (
            <div className="banner">
              <span>{t("draft.found", { name: doc.path })}</span>
              <button onClick={() => resolveDraft(true)}>{t("draft.restore")}</button>
              <button onClick={() => resolveDraft(false)}>{t("draft.discard")}</button>
            </div>
          )}
          {doc?.conflict && !comparing && (
            <div className="banner warn">
              <strong>{t("conflict.title", { name: doc.path })}</strong>
              <span>{t("conflict.body")}</span>
              <button onClick={() => setComparing(true)}>{t("conflict.compare")}</button>
            </div>
          )}
          {/* A mixed-EOL note opens read-only; conversion is the way forward,
              and it keeps the old bytes in `conflicts/`. */}
          {doc?.readOnly === "mixed_eol" && (
            <div className="banner warn">
              <span>{t("readonly.mixed_eol")}</span>
              <button onClick={() => convertEol("Lf").catch(fail)}>{t("eol.toLf")}</button>
              <button onClick={() => convertEol("CrLf").catch(fail)}>{t("eol.toCrLf")}</button>
            </div>
          )}
          {/* Not being able to watch is a state of the workspace, not a
              failure: the app polls instead and says why, and the inotify limit
              arrives with the sysctl that raises it (ARCHITECTURE.md §8). */}
          {degraded && (
            <div className="banner">
              <span>{t("watch.degraded", { reason: degraded })}</span>
            </div>
          )}
          {/* Partly watched is its own state, and it is stated with a number.
              A full watch table costs only the directories that did not fit
              (ADR-034), and the sysctl that raises it is the one thing the user
              can do about it — so the count and the command go together. */}
          {!degraded && watch && watch.over_limit > 0 && (
            <div className="banner">
              <span>{t("watch.overLimit", { count: watch.over_limit })}</span>
            </div>
          )}
          {/* And a folder the app cannot read is reported rather than silently
              missing from the watch — one of them is not a reason to stop
              watching the other twenty thousand. */}
          {!degraded && watch && watch.unreadable > 0 && (
            <div className="banner">
              <span>{t("watch.unreadable", { count: watch.unreadable })}</span>
            </div>
          )}
          {/* A workspace opened read-only says so, and why, before the first
              save fails (R6-42). The core has carried the reason since the
              `TooNew` case was handled; nothing here read it. */}
          <ReadOnlyBanner readOnly={info?.read_only ?? null} />
          {wsError && <div className="banner warn">{errorText(wsError)}</div>}
          {/* Something went right and the user has to be told which of two
              things it was — a delete that can be undone is not the same event
              as one that cannot (scope §7.7). */}
          {(notice || moved) && (
            <div className="banner">
              <span>{notice ?? (moved && t("workspace.moved", moved))}</span>
              <button onClick={clearNote}>{t("notice.dismiss")}</button>
            </div>
          )}

          {comparing && doc?.conflict ? (
            <Compare />
          ) : (
            <div className={`panes pane-${view}`} ref={panes} id="note-panel" role="tabpanel">
              {!doc ? (
                <section className="workspace-start" aria-labelledby="workspace-start-title">
                  <FolderOpen className="workspace-symbol" size={24} aria-hidden="true" />
                  <h1 id="workspace-start-title">{info.display_name}</h1>
                  <p>{noVisibleNotes ? t("workspace.noVisibleNotes") : t("workspace.selectNote")}</p>
                  <div className="workspace-actions">
                    {!noVisibleNotes && (
                      <button className="action-button action-primary" onClick={() => setPalette("files")}>
                        <Search size={16} aria-hidden="true" />{t("workspace.findNote")}
                      </button>
                    )}
                    {!info.read_only && (
                      <button className={noVisibleNotes ? "action-button action-primary" : "action-button"} onClick={newNote}>
                        <FilePlus2 size={16} aria-hidden="true" />{t("tree.newNote")}
                      </button>
                    )}
                  </div>
                </section>
              ) : view !== "preview" && <Editor />}
              {view === "split" && doc && <Divider panes={panes} />}
              {view !== "source" && doc && <Preview />}
            </div>
          )}
          </>}
        </main>
      </div>

      <Dialog />
      <ReferenceReview />
      <WikiDialog/>
      {palette && (
        <Palette mode={palette} commands={commands} onClose={() => setPalette(null)} />
      )}
      {settingsOpen && (
        <SettingsPanel onClose={() => setSettingsOpen(false)} onChanged={applySettings} />
      )}
      {aboutOpen && <AboutDialog onClose={() => setAboutOpen(false)} />}
      {guideOpen && <MarkdownGuideDialog onClose={() => setGuideOpen(false)} />}
      <StatusBar />
    </div>
  );
}

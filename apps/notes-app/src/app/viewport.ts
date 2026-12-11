/**
 * The part of the window the user can see, for a phone keyboard.
 *
 * iOS does not shrink the layout viewport when the on-screen keyboard opens: the
 * keyboard covers the bottom of the page, and WKWebView scrolls the document to
 * bring the caret into view. Seen in the Simulator on 11/12/2026: the Markdown
 * row (`.mdbar`) sat under the keyboard, and the page, shifted sideways, stayed
 * shifted after the keyboard closed, with the rail and the status bar off
 * screen. (The zoom that came with it was iOS's own, for a field whose text is
 * under 16px; on a touch screen the editor and the fields are 16px instead, in
 * `styles.css`, so that pinch-to-zoom can stay on.)
 *
 * So the layout is sized to the visual viewport instead (`--viewport-height`,
 * read by `.sync-shell`), which puts the bottom of the app, the Markdown row
 * included, right above the keyboard; and since nothing then needs scrolling,
 * any scroll of the document is put back. Where there is no `visualViewport`,
 * or nothing covers the window (a desktop, or the keyboard closed), the
 * variable is unset, the shell is the window's height and nothing moves.
 *
 * A pinch does not trip it. Measured in the Simulator on 11/12 at a scale of
 * 1.78: `innerHeight` shrinks with the visual viewport (491 and 491), so the
 * variable stays unset and the shell keeps the window's height; and the zoomed
 * view, panned to either edge, stayed where it was put.
 */
export function trackVisualViewport(win: Window = window): () => void {
  const view = win.visualViewport;
  if (!view) return () => {};
  const root = win.document.documentElement;
  const apply = () => {
    // Only while something covers part of the window; otherwise the shell is
    // the window's height, as it always was.
    const height = view.height;
    if (height > 0 && height < win.innerHeight - 1) {
      root.style.setProperty("--viewport-height", `${Math.round(height)}px`);
    } else {
      root.style.removeProperty("--viewport-height");
    }
    if (win.scrollX !== 0 || win.scrollY !== 0) win.scrollTo(0, 0);
  };
  view.addEventListener("resize", apply);
  view.addEventListener("scroll", apply);
  win.addEventListener("resize", apply);
  win.addEventListener("scroll", apply);
  apply();
  return () => {
    view.removeEventListener("resize", apply);
    view.removeEventListener("scroll", apply);
    win.removeEventListener("resize", apply);
    win.removeEventListener("scroll", apply);
  };
}

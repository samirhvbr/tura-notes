import { useEffect, useRef } from "react";
import { createPortal } from "react-dom";
import * as ipc from "../ipc";
import { errorText } from "../app/StatusBar";
import { t } from "../i18n";
import { RenderedHtml } from "../preview/Preview";
import { usePrint } from "./print";
import { fitTables } from "./tables";

/** How long a picture may hold the dialog back. A remote one that never answers
 *  prints as an empty space rather than leaving the button doing nothing. */
const PICTURES_MS = 5000;
/** WebKit passes a new page title on in a later task, and the dialog reads it
 *  as it opens: without this pause the PDF was offered as "Tura Notes". */
const TITLE_MS = 50;

/**
 * The sheet of paper: the note being printed, beside the application and not
 * inside it. On screen it is not displayed; on paper it is the only thing that
 * is (`@media print` in `styles.css`). The panes cannot be printed as they are,
 * because they scroll: a printed scroller is cut at its first screenful.
 */
export function PrintSheet() {
  const job = usePrint((s) => s.job);
  const error = usePrint((s) => s.error);
  const sheet = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!job || !sheet.current) return;
    let live = true;
    const { opened, finish, fail } = usePrint.getState();
    // The dialog names the PDF after the page.
    const title = document.title;
    document.title = job.title;
    window.addEventListener("afterprint", finish);
    fitTables(sheet.current);
    void Promise.all([picturesReady(sheet.current), pause(TITLE_MS)])
      .then(async () => {
        if (!live) return;
        if (!(await ipc.pagePrint())) window.print();
        opened();
      })
      .catch(fail);
    return () => {
      live = false;
      window.removeEventListener("afterprint", finish);
      document.title = title;
    };
  }, [job]);

  return (
    <>
      {error && (
        <div className="banner warn" role="alert">
          <strong>{t("print.failed")}</strong>
          <span>{errorText(error)}</span>
          <button onClick={() => usePrint.setState({ error: null })}>{t("notice.dismiss")}</button>
        </div>
      )}
      {job &&
        createPortal(
          <div className="print-sheet" ref={sheet} aria-hidden="true">
            <RenderedHtml className="preview" html={job.html} />
          </div>,
          document.body,
        )}
    </>
  );
}

/** Every picture decoded, or refused, before the page is laid out for paper. */
async function picturesReady(sheet: HTMLElement): Promise<void> {
  const pictures = [...sheet.querySelectorAll("img")].map((i) => i.decode().catch(() => {}));
  if (!pictures.length) return;
  await Promise.race([Promise.all(pictures), pause(PICTURES_MS)]);
}

const pause = (ms: number) => new Promise<void>((done) => setTimeout(done, ms));

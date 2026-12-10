import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { t } from "../i18n";

/**
 * What became of a `tura://` link the system handed to the application (ADR-105,
 * `docs/PAIRING.md`). Rust keeps the link and checks it against the sign-in this
 * application started; the page is told only this, never the link.
 */
export type PairLinkOutcome = "returned" | "no_sign_in" | "not_this_sign_in";

/** The sign-in panels waiting for the browser, newest last. */
const waiting: Array<() => void> = [];

/**
 * A sign-in panel that is waiting for the browser registers here, and is called
 * when the site's link has come back for its sign-in. Only the newest waiter is
 * called: Rust holds one sign-in, the one started last. Returns the function that
 * stops waiting.
 */
export function awaitPairLink(onReturned: () => void): () => void {
  waiting.push(onReturned);
  return () => {
    const at = waiting.lastIndexOf(onReturned);
    if (at >= 0) waiting.splice(at, 1);
  };
}

/**
 * The link's outcome where the person is looking, whatever screen is open: a
 * refusal is said here, and a link that came back with no panel waiting for it
 * says that the sign-in has to be started again.
 */
export function PairLinkNotice() {
  const [text, setText] = useState("");
  useEffect(() => {
    let live = true;
    let stop: (() => void) | undefined;
    listen<PairLinkOutcome>("pair:link", ({ payload }) => {
      if (payload === "returned") {
        const latest = waiting[waiting.length - 1];
        if (latest) {
          setText("");
          latest();
        } else {
          setText(t("remote.signin.link.closed"));
        }
      } else if (payload === "no_sign_in") {
        setText(t("remote.signin.link.noSignIn"));
      } else {
        setText(t("remote.signin.link.notThis"));
      }
    })
      .then((off) => (live ? (stop = off) : off()))
      // In a browser preview there is no shell to hand a link over.
      .catch(() => {});
    return () => {
      live = false;
      stop?.();
    };
  }, []);
  if (!text) return null;
  return (
    <div className="banner warn" role="status">
      <span>{text}</span>
      <button onClick={() => setText("")}>{t("notice.dismiss")}</button>
    </div>
  );
}

import { Printer } from "lucide-react";
import { canPrint } from "../app/platform";
import { t } from "../i18n";
import { printNote, usePrint } from "./print";

/** Print, in the header of a local note and of a remote one alike. */
export function PrintButton() {
  const busy = usePrint((s) => s.busy);
  if (!canPrint()) return null;
  return (
    <button
      type="button"
      className="icon-btn"
      aria-label={t("note.print")}
      title={t("note.print")}
      disabled={busy}
      onClick={() => void printNote()}
    >
      <Printer size={15} aria-hidden="true" />
    </button>
  );
}

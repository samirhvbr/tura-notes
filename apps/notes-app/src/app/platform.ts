import * as ipc from "../ipc";

/**
 * Whether the application runs in a sandbox of its own (iOS), read once before
 * the first render (`main.tsx`).
 *
 * A screen asks it to leave out what has no meaning there, without drawing it
 * first and taking it away a moment later: "Check for updates" (the App Store
 * updates an iOS app, and the app's own updater is desktop-only) and "Open
 * received workspace" (a folder a desktop `notes-sync-client` writes). It also
 * picks the iOS way of reaching a folder: the system picker, whose grant the
 * core keeps, and a remembered folder reopened by its id (ADR-115), where the
 * desktop uses the dialog plugin and a path. The answer is the `sandbox_root`
 * command's, the same one that makes "Create Workspace" use the app's own
 * folder; until it is read, and wherever it cannot be, the answer is "no",
 * which is the desktop's.
 */
let sandbox = false;

export function inSandbox(): boolean {
  return sandbox;
}

export async function readSandbox(timeoutMs = 1000): Promise<void> {
  const asked = Promise.resolve()
    .then(() => ipc.sandboxRoot())
    .catch(() => null);
  const late = new Promise<null>((resolve) => setTimeout(() => resolve(null), timeoutMs));
  sandbox = (await Promise.race([asked, late])) !== null;
}

/**
 * Whether the webview can open a print dialog. The desktop ones can. On iOS and
 * Android neither the page nor Tauri has one, so the button is left out there
 * rather than drawn and doing nothing (ADR-116).
 */
export function canPrint(): boolean {
  return !sandbox && !/Android/i.test(navigator.userAgent);
}

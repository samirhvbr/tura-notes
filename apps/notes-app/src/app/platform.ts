import * as ipc from "../ipc";

/**
 * Whether the application runs in a sandbox of its own with no folder chooser
 * (iOS), read once before the first render (`main.tsx`).
 *
 * A screen asks it to leave out what has no meaning there, without drawing it
 * first and taking it away a moment later: "Check for updates" (the App Store
 * updates an iOS app, and the app's own updater is desktop-only) and "Open
 * received workspace" (a folder a desktop `notes-sync-client` writes, chosen
 * with a folder picker iOS does not have). The answer is the `sandbox_root`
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

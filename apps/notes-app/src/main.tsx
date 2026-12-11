import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { UpdaterShell } from "./app/Updater";
import { ReceivedSyncShell } from "./app/ReceivedSync";
import { trackVisualViewport } from "./app/viewport";
import { readSandbox } from "./app/platform";
import "./styles.css";

trackVisualViewport();

// What the screens leave out on iOS is known before the first one is drawn
// (`app/platform.ts`); the answer comes from one IPC call.
void readSandbox().then(() => {
  ReactDOM.createRoot(document.getElementById("root")!).render(
    <React.StrictMode>
      <UpdaterShell><ReceivedSyncShell><App /></ReceivedSyncShell></UpdaterShell>
    </React.StrictMode>
  );
});

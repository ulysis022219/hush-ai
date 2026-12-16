import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { ErrorBoundary } from "./components/ErrorBoundary";
import { answerFrameChecks, logLine } from "./lib/ipc";
import "./styles.css";

window.addEventListener("error", (e) => logLine(`${e.message} (${e.filename}:${e.lineno})`));
window.addEventListener("unhandledrejection", (e) => logLine(`Unhandled: ${String(e.reason)}`));
answerFrameChecks();

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <ErrorBoundary>
      <App />
    </ErrorBoundary>
  </StrictMode>,
);

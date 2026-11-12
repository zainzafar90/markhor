import { inDesktopApp } from "../shell/shell-bridge.ts";

/* same literal as WARM_KIND; worker must stay standalone */
const WARM_KIND = "markhor-offline-warm";

/* the worker drops API and foreign urls */
function loadedFiles(): string[] {
  const files = performance
    .getEntriesByType("resource")
    .map((entry) => entry.name)
    .filter((name) => name.startsWith(`${location.origin}/`));

  return ["/", ...new Set(files)];
}

/* desktop app keeps its own offline page */
export function registerOfflineWorker(): void {
  if (import.meta.env.DEV || inDesktopApp() || !("serviceWorker" in navigator)) {
    return;
  }

  navigator.serviceWorker
    .register("/push-worker.js")
    .then(() => navigator.serviceWorker.ready)
    .then((registration) => {
      registration.active?.postMessage({ kind: WARM_KIND, urls: loadedFiles() });
    })
    .catch((error: unknown) => {
      console.error("markhor: offline worker did not register", error);
    });
}

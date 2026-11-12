import { inDesktopApp } from "../shell/shell-bridge.ts";

function register(): void {
  navigator.serviceWorker.register("/push-worker.js").catch((error: unknown) => {
    console.error("markhor: offline worker did not register", error);
  });
}

/* desktop app keeps its own offline page */
export function registerOfflineWorker(): void {
  if (import.meta.env.DEV || inDesktopApp() || !("serviceWorker" in navigator)) {
    return;
  }

  /* precache must not compete with first paint */
  if (document.readyState === "complete") {
    register();
  } else {
    window.addEventListener("load", register, { once: true });
  }
}

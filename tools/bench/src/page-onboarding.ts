/* the setup dialog and its parts, as the web app names them */
export const SETUP_DIALOG = "dialog.onboarding[open]";

export const WELCOME_TITLE = "dialog.onboarding[open] h1";

export const AGENTS_TITLE = 'dialog.onboarding[open] h1:has-text("Your agents")';

export const MACHINE_SECTION = ".onboarding-machine";

export const AGENT_ROW = ".onboarding-agent";

/* the lazy setup module; a dev server serves it by path */
export const SETUP_MODULE = "onboarding-flow";

export type FirstRunMarks = { shell: number; welcome: number };

declare global {
  interface Window {
    markhorFirstRun?: FirstRunMarks;
    markhorScanStart?: number;
  }
}

/* self-contained, runs before the page: shell mounted, then Welcome there */
export function installFirstRunMarks(): void {
  const marks: FirstRunMarks = { shell: -1, welcome: -1 };

  window.markhorFirstRun = marks;

  const watch = new MutationObserver(() => {
    if (marks.shell < 0 && document.querySelector(".app") !== null) {
      marks.shell = performance.now();
    }

    if (marks.welcome < 0 && document.querySelector("dialog.onboarding[open] h1") !== null) {
      marks.welcome = performance.now();
      watch.disconnect();
    }
  });

  watch.observe(document, { childList: true, subtree: true, attributes: true });
}

/* self-contained: the frame after Welcome shows, from the shell mounting */
export async function welcomePaintMs(): Promise<number> {
  const marks = window.markhorFirstRun;
  const probe = window.markhorBench;

  if (marks === undefined || probe === undefined || marks.shell < 0 || marks.welcome < 0) {
    throw new Error("the first-run marks or the probe are missing");
  }

  const stamp = await probe.paint();

  return stamp.end - marks.shell;
}

/* self-contained: the clock starts on the click, not on Playwright's wait for it */
export function armScanClock(): void {
  document.addEventListener(
    "click",
    () => {
      window.markhorScanStart = performance.now();
    },
    { once: true, capture: true },
  );
}

export async function scanPaintMs(): Promise<number> {
  const start = window.markhorScanStart;
  const probe = window.markhorBench;

  if (start === undefined || probe === undefined) {
    throw new Error("the scan clock or the probe is missing");
  }

  const stamp = await probe.paint();

  return stamp.end - start;
}

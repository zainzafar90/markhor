type Wait = { state: "lost" | "connected"; timeoutMs: number };

/* self-contained; resolves when the app's connection state matches */
export function waitConnectionInPage(wait: Wait): Promise<void> {
  const reached = (): boolean =>
    wait.state === "connected"
      ? document.querySelector('[data-connection="connected"]') !== null
      : document.querySelector('[data-connection]:not([data-connection="connected"])') !== null;

  return new Promise((resolve, reject) => {
    const finish = (error: Error | null): void => {
      clearTimeout(timer);
      observer.disconnect();

      if (error === null) {
        resolve();
      } else {
        reject(error);
      }
    };
    const observer = new MutationObserver(() => {
      if (reached()) {
        finish(null);
      }
    });
    const timer = setTimeout(
      () => finish(new Error(`connection never became ${wait.state}`)),
      wait.timeoutMs,
    );

    observer.observe(document.documentElement, {
      subtree: true,
      childList: true,
      attributes: true,
      attributeFilter: ["data-connection"],
    });

    if (reached()) {
      finish(null);
    }
  });
}

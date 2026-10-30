export type FirstRows = { ms: number; phase: string };

declare global {
  interface Window {
    markhorFirstRows?: FirstRows;
  }
}

/* init script: ms from navigation to the first painted transcript rows */
export function installFirstRowsProbe(): void {
  const observer = new MutationObserver(() => {
    const transcript = document.querySelector<HTMLElement>(".transcript");

    if (!transcript?.querySelector(".transcript-row")) {
      return;
    }

    const phase = transcript.dataset["phase"] ?? "";

    observer.disconnect();
    requestAnimationFrame(() => {
      const channel = new MessageChannel();

      channel.port1.addEventListener(
        "message",
        () => {
          window.markhorFirstRows = { ms: performance.now(), phase };
        },
        { once: true },
      );
      channel.port1.start();
      channel.port2.postMessage(null);
    });
  });

  observer.observe(document, { subtree: true, childList: true });
}

/* S18 only: same probe as the S6 bench */
(() => {
  if (window.top !== window || location.protocol === "tauri:") {
    return;
  }

  const observer = new MutationObserver(() => {
    const transcript = document.querySelector(".transcript");

    if (!transcript?.querySelector(".transcript-row")) {
      return;
    }

    observer.disconnect();
    requestAnimationFrame(() => {
      const channel = new MessageChannel();

      channel.port1.onmessage = () => {
        const epochMs = performance.timeOrigin + performance.now();

        window.__TAURI_INTERNALS__?.invoke("shell_first_rows", { epochMs, navigationMs: performance.timeOrigin });
      };
      channel.port2.postMessage(null);
    });
  });

  observer.observe(document, { subtree: true, childList: true });
})();

/* shell bridge; the web app stays unchanged */
(() => {
  if (window.top !== window || window.__markhorShell || location.protocol === "tauri:") {
    return;
  }

  const invoke = (cmd, args) => {
    const ipc = window.__TAURI_INTERNALS__;

    return ipc
      ? ipc.invoke(cmd, args).catch((error) => console.warn(`markhor shell: ${cmd} failed`, error))
      : Promise.resolve();
  };

  /* event streams are cut on wake */
  const streams = new Set();
  const plainFetch = window.fetch.bind(window);

  window.fetch = (input, init = {}) => {
    const url = typeof input === "string" ? input : input instanceof URL ? input.href : input.url;

    if (!url.includes("/v1/events?")) {
      return plainFetch(input, init);
    }

    const controller = new AbortController();
    const forget = () => streams.delete(controller);

    init.signal?.addEventListener("abort", () => controller.abort(), { once: true });
    controller.signal.addEventListener("abort", forget, { once: true });
    streams.add(controller);

    const request = () => plainFetch(input, { ...init, signal: controller.signal });

    /* dead pooled socket after wake; GET is safe */
    return request().catch((error) => {
      if (controller.signal.aborted) {
        throw error;
      }

      return request();
    });
  };

  const shell = {
    wake() {
      for (const controller of [...streams]) {
        controller.abort();
      }
    },
    focusComposer() {
      document.querySelector(".composer-input")?.focus();
    },
    openChat(id) {
      history.pushState(null, "", `/?c=${encodeURIComponent(id)}`);
      dispatchEvent(new PopStateEvent("popstate"));
    },
  };

  /* dictation: commands reject with { reason, message } */
  const dictationListeners = new Set();
  const call = (cmd, args) => {
    const ipc = window.__TAURI_INTERNALS__;

    return ipc
      ? ipc.invoke(cmd, args)
      : Promise.reject({ reason: "unavailable", message: "The app bridge is missing" });
  };

  shell.dictation = {
    start: (language) => call("dictation_start", { language }),
    stop: () => call("dictation_stop"),
    cancel: () => call("dictation_cancel"),
    languages: () => call("dictation_languages"),
    openSettings: () => call("dictation_open_settings"),
    subscribe(listener) {
      dictationListeners.add(listener);

      return () => dictationListeners.delete(listener);
    },
  };
  /* the app calls this with each speech event */
  shell.dictationEvent = (event) => {
    for (const listener of [...dictationListeners]) {
      listener(event);
    }
  };

  /* read aloud: the macOS voice; results arrive as speechEvent */
  const speechListeners = new Set();

  shell.speech = {
    speak: (text, rate) => call("speech_speak", { text, rate }),
    pause: () => call("speech_pause"),
    resume: () => call("speech_resume"),
    stop: () => call("speech_stop"),
    subscribe(listener) {
      speechListeners.add(listener);

      return () => speechListeners.delete(listener);
    },
  };
  shell.speechEvent = (event) => {
    for (const listener of [...speechListeners]) {
      listener(event);
    }
  };
  /* a reload must not leave the voice talking */
  addEventListener("pagehide", () => void invoke("speech_stop"));

  /* a preview opens in its own window; only a sign-in address is accepted there */
  shell.preview = { popOut: (url) => call("preview_pop_out", { url }) };

  Object.defineProperty(window, "__markhorShell", { value: shell });
  /* a page from an older server reads this name */
  Object.defineProperty(window, "__zenroShell", { value: shell });

  /* the menu bar item follows this token */
  const TOKEN_KEYS = ["markhor.token", "zenro.token"];
  let sent;
  const report = () => {
    let token = null;

    try {
      token = TOKEN_KEYS.map((key) => localStorage.getItem(key)).find(Boolean) ?? null;
    } catch {
      token = null;
    }

    if (token !== sent) {
      sent = token;
      void invoke("shell_page_token", { token });
    }
  };
  const plainSet = Storage.prototype.setItem;
  const plainRemove = Storage.prototype.removeItem;

  Storage.prototype.setItem = function (key, value) {
    plainSet.call(this, key, value);

    if (TOKEN_KEYS.includes(key)) {
      queueMicrotask(report);
    }
  };
  Storage.prototype.removeItem = function (key) {
    plainRemove.call(this, key);

    if (TOKEN_KEYS.includes(key)) {
      queueMicrotask(report);
    }
  };

  addEventListener("DOMContentLoaded", report, { once: true });
  addEventListener("storage", report);
})();

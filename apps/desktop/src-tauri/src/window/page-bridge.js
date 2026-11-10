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

  let heldPrompt = null;
  const shell = {
    wake() {
      for (const controller of [...streams]) {
        controller.abort();
      }
    },
    focusComposer() {
      document.querySelector(".composer-input")?.focus();
    },
    mac: /Mac/.test(navigator.platform),
    /* menu items reach the app as commands */
    command(name) {
      dispatchEvent(new CustomEvent("markhor:command", { detail: name }));
    },
    /* held for the app until it mounts */
    newChat(prompt) {
      heldPrompt = prompt;
      dispatchEvent(new CustomEvent("markhor:new-chat-prompt"));
    },
    takePrompt() {
      const prompt = heldPrompt;

      heldPrompt = null;
      return prompt;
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

  /* results arrive as speechEvent */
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

  shell.focusShortcut = { read: () => call("shell_global_shortcut") };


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

  /* preview window accepts only sign-in addresses */
  shell.preview = { popOut: (url) => call("preview_pop_out", { url }) };

  /* paths on this Mac only; Rust re-checks */
  shell.folder = { reveal: (path) => call("folder_reveal", { path }) };

  /* editor links open under chat folder only */
  shell.editor = {
    open: (url, root) => call("editor_open", { url, root }),
    installed: () => call("editors_installed", {}),
  };

  /* shortcuts file on this Mac; Rust re-checks */
  shell.shortcutsFile = {
    read: () => call("shell_shortcuts_read"),
    write: (text) => call("shell_shortcuts_write", { text }),
    hydrate: (local) => call("shell_shortcuts_hydrate", { local }),
  };

  /* safe desktop settings; Rust validates */
  shell.desktopPrefs = {
    read: () => call("desktop_prefs_read"),
    write: (prefs) => call("desktop_prefs_write", { prefs }),
  };

  /* link the markhor command; Rust checks paths */
  shell.cliShim = {
    state: () => call("cli_shim_state"),
    install: () => call("cli_shim_install"),
    remove: () => call("cli_shim_remove"),
  };

  /* Rust checks signature, needs click */
  shell.updater = {
    state: () => call("updater_state"),
    check: () => call("updater_check"),
    install: () => call("updater_install"),
    restart: () => call("updater_restart"),
  };

  Object.defineProperty(window, "__markhorShell", { value: shell });

  /* the menu bar item follows this token */
  const TOKEN_KEY = "markhor.token";
  let sent;
  const report = () => {
    let token = null;

    try {
      token = localStorage.getItem(TOKEN_KEY);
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

    if (key === TOKEN_KEY) {
      queueMicrotask(report);
    }
  };
  Storage.prototype.removeItem = function (key) {
    plainRemove.call(this, key);

    if (key === TOKEN_KEY) {
      queueMicrotask(report);
    }
  };

  addEventListener("DOMContentLoaded", report, { once: true });
  addEventListener("storage", report);
})();

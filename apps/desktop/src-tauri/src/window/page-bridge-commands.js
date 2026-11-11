  /* preview window accepts only sign-in addresses */
  shell.preview = { popOut: (url) => call("preview_pop_out", { url }) };

  /* paths on this Mac only; Rust re-checks */
  shell.folder = { reveal: (path) => call("folder_reveal", { path }) };

  /* Mac only; user picks the window, bytes return */
  if (shell.mac) {
    shell.screenCapture = { window: () => call("screen_capture_window") };
  }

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

  /* Mac: Keychain holds the token, page memory only */
  if (shell.mac) {
    shell.token = {
      read: () => call("shell_token_read"),
      save: (token) => call("shell_token_save", { token }),
    };
    shell.pairedToken = {
      read: (url) => call("shell_paired_token_read", { url }),
      save: (url, token, expected) => call("shell_paired_token_save", { url, token, expected }),
    };
  }

  Object.defineProperty(window, "__markhorShell", { value: shell });

  if (shell.mac) {
    return;
  }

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

/* mobile shell bridge; the token lives in the Keychain, not the web view */
(() => {
  if (window.top !== window || window.__markhorShell || location.protocol === "tauri:") {
    return;
  }

  const credentialKeys = new Set([
    "markhor.token",
    "zenro.token",
    "zenro.environments.v1",
    "zenro.environments.v2",
  ]);
  let cleanupFailed = false;
  const invoke = (cmd, args) => {
    if (cleanupFailed) {
      return Promise.reject(new Error("Cannot clear legacy credentials. Reopen the app to retry."));
    }

    const ipc = window.__TAURI_INTERNALS__;

    if (!ipc) {
      return Promise.reject(new Error("The mobile credential bridge is unavailable."));
    }

    return ipc.invoke(cmd, args);
  };
  const plainGet = Storage.prototype.getItem;
  const plainSet = Storage.prototype.setItem;
  const plainRemove = Storage.prototype.removeItem;

  try {
    for (const storage of [window.localStorage, window.sessionStorage]) {
      for (const key of credentialKeys) {
        plainRemove.call(storage, key);
      }
    }
  } catch {
    cleanupFailed = true;
  }

  Storage.prototype.getItem = function (key) {
    return credentialKeys.has(String(key)) ? null : plainGet.call(this, key);
  };
  Storage.prototype.setItem = function (key, value) {
    if (credentialKeys.has(String(key))) {
      throw new Error("Credentials require Keychain; additional servers are unavailable.");
    }

    return plainSet.call(this, key, value);
  };
  Storage.prototype.removeItem = function (key) {
    return plainRemove.call(this, key);
  };

  const shell = {
    mobile: true,
    readToken: () => invoke("mobile_page_token"),
    storeToken: (token) => invoke("mobile_store_token", { token }),
    haptic: (kind) => invoke("haptic", { kind }),
  };

  Object.defineProperty(window, "__markhorShell", { value: shell });
  /* a page from an older server reads this name */
  Object.defineProperty(window, "__zenroShell", { value: shell });
})();

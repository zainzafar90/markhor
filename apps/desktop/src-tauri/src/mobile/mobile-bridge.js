/* mobile shell bridge; the token lives in the Keychain, not the web view */
(() => {
  if (window.top !== window || window.__zenroShell || location.protocol === "tauri:") {
    return;
  }

  const TOKEN_KEY = "zenro.token";
  const invoke = (cmd, args) => {
    const ipc = window.__TAURI_INTERNALS__;

    return ipc
      ? ipc.invoke(cmd, args).catch((error) => console.warn(`zenro shell: ${cmd} failed`, error))
      : Promise.resolve();
  };

  /* held in memory; the shell re-seeds it as #token= on each load */
  let token = null;
  const plainGet = Storage.prototype.getItem;
  const plainSet = Storage.prototype.setItem;
  const plainRemove = Storage.prototype.removeItem;
  const isTokenSlot = (storage, key) => storage === window.localStorage && key === TOKEN_KEY;

  Storage.prototype.getItem = function (key) {
    return isTokenSlot(this, key) ? token : plainGet.call(this, key);
  };
  Storage.prototype.setItem = function (key, value) {
    if (!isTokenSlot(this, key)) {
      return plainSet.call(this, key, value);
    }

    token = String(value);
    void invoke("mobile_page_token", { token });
  };
  Storage.prototype.removeItem = function (key) {
    if (!isTokenSlot(this, key)) {
      return plainRemove.call(this, key);
    }

    token = null;
    void invoke("mobile_page_token", { token: null });
  };

  Object.defineProperty(window, "__zenroShell", {
    value: { haptic: (kind) => invoke("haptic", { kind }) },
  });
})();

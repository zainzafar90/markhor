/* previewed pages get no capture or notifications */
(() => {
  const refuse = () => Promise.reject(new DOMException("Permission denied", "NotAllowedError"));
  /* locked so the page cannot put the native method back */
  const lock = (target, name, value) =>
    Object.defineProperty(target, name, { value, writable: false, configurable: false });

  if (typeof MediaDevices === "function") {
    lock(MediaDevices.prototype, "getUserMedia", refuse);
    lock(MediaDevices.prototype, "getDisplayMedia", refuse);
  }

  for (const name of ["getUserMedia", "webkitGetUserMedia"]) {
    if (typeof Navigator === "function" && name in Navigator.prototype) {
      lock(Navigator.prototype, name, refuse);
    }
  }

  for (const name of ["SpeechRecognition", "webkitSpeechRecognition"]) {
    if (name in window) {
      lock(window, name, undefined);
    }
  }

  if (typeof Notification === "function") {
    lock(Notification, "requestPermission", () => Promise.resolve("denied"));
    Object.defineProperty(Notification, "permission", {
      get: () => "denied",
      configurable: false,
    });
  }
})();

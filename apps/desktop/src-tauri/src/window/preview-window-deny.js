/* previewed pages get no capture or notifications */
(() => {
  const refuse = () => Promise.reject(new DOMException("Permission denied", "NotAllowedError"));
  const media = navigator.mediaDevices;

  if (media) {
    media.getUserMedia = refuse;
    media.getDisplayMedia = refuse;
  }

  if (typeof Notification === "function") {
    Notification.requestPermission = () => Promise.resolve("denied");
    Object.defineProperty(Notification, "permission", { get: () => "denied" });
  }
})();

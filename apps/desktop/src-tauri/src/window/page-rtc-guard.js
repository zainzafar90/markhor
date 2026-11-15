/* WebKit ignores webrtc 'block'; opaque frames only */
(() => {
  if (self.origin !== "null") {
    return;
  }

  for (const name of ["RTCPeerConnection", "webkitRTCPeerConnection", "RTCDataChannel"]) {
    try {
      delete window[name];
    } catch (_) {}
    try {
      Object.defineProperty(window, name, { value: undefined, writable: false, configurable: false });
    } catch (_) {}
  }
})();

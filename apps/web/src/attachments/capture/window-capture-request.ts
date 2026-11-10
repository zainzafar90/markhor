const requests = new EventTarget();
const REQUEST = "capture";

/* palette asks the composer to capture */
export function requestWindowCapture(): void {
  requests.dispatchEvent(new Event(REQUEST, { cancelable: true }));
}

/* first composer claims; side chat stays quiet */
export function onWindowCaptureRequest(handler: () => void): () => void {
  function claim(event: Event): void {
    if (event.defaultPrevented) {
      return;
    }

    event.preventDefault();
    handler();
  }

  requests.addEventListener(REQUEST, claim);

  return () => requests.removeEventListener(REQUEST, claim);
}

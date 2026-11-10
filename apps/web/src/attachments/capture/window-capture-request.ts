const requests = new EventTarget();
const REQUEST = "capture";

/* palette asks the composer to capture */
export function requestWindowCapture(): void {
  requests.dispatchEvent(new Event(REQUEST));
}

export function onWindowCaptureRequest(handler: () => void): () => void {
  requests.addEventListener(REQUEST, handler);

  return () => requests.removeEventListener(REQUEST, handler);
}

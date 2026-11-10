export type CaptureTarget = { envKey: string; conversationId: string };

const requests = new EventTarget();
const REQUEST = "capture";

/* palette asks the selected chat's composer */
export function requestWindowCapture(target: CaptureTarget): void {
  requests.dispatchEvent(new CustomEvent(REQUEST, { cancelable: true, detail: target }));
}

/* only the targeted composer claims */
export function onWindowCaptureRequest(self: CaptureTarget, handler: () => void): () => void {
  function claim(event: Event): void {
    const target = (event as CustomEvent<CaptureTarget>).detail;

    if (
      event.defaultPrevented ||
      target.envKey !== self.envKey ||
      target.conversationId !== self.conversationId
    ) {
      return;
    }

    event.preventDefault();
    handler();
  }

  requests.addEventListener(REQUEST, claim);

  return () => requests.removeEventListener(REQUEST, claim);
}

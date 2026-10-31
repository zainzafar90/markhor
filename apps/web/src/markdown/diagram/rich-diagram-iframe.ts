import type { FrameEvents, FramePort } from "./rich-diagram-frame-types.ts";
import { frameDocument } from "./rich-diagram-frame.ts";
import { frameNonce } from "./rich-diagram-nonce.ts";
import { parseFrameReply } from "./rich-diagram-protocol.ts";

const FRAME_TAG = "iframe";

/* off-screen but laid out: the engine measures text */
const FRAME_STYLE =
  "position:fixed;left:-10000px;top:0;width:1200px;height:800px;border:0;visibility:hidden";

/* no allow-same-origin: frame stays isolated */
export function openDiagramFrame(doc: Document, engineUrl: string, events: FrameEvents): FramePort {
  const frame = doc.createElement(FRAME_TAG);

  frame.setAttribute("sandbox", "allow-scripts");
  frame.setAttribute("aria-hidden", "true");
  frame.tabIndex = -1;
  frame.style.cssText = FRAME_STYLE;
  frame.srcdoc = frameDocument(engineUrl, frameNonce());

  const onMessage = (event: MessageEvent<unknown>): void => {
    if (event.source !== frame.contentWindow) {
      return;
    }

    const reply = parseFrameReply(event.data);

    if (reply !== null) {
      events.onReply(reply);
    }
  };

  window.addEventListener("message", onMessage);
  doc.body.append(frame);

  return {
    post: (request) => frame.contentWindow?.postMessage(request, "*"),
    destroy: () => {
      window.removeEventListener("message", onMessage);
      frame.remove();
    },
  };
}

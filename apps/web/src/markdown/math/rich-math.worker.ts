import { answerMathRequest, type MathRequest } from "./rich-math-protocol.ts";

self.addEventListener("message", (event: MessageEvent<MathRequest>) => {
  self.postMessage(answerMathRequest(event.data), { transfer: [] });
});

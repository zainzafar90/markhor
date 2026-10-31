import { answerParseRequest, type ParseRequest } from "./markdown-protocol.ts";

self.addEventListener("message", (event: MessageEvent<ParseRequest>) => {
  self.postMessage(answerParseRequest(event.data), { transfer: [] });
});

import { markdownClient } from "../markdown/blocks/use-parsed-markdown.ts";
import type { ParseInput } from "../markdown/parse/markdown-protocol.ts";
import { singleDollarFlag } from "../markdown/rich/rich-flag-store.ts";
import type { MdDocument } from "../markdown/parse/markdown-tree.ts";

const PARSE_TIMEOUT_MS = 8_000;

const PREPARE_FAILED = "Could not prepare this reply for reading";

/* screen's tree: cache first, else parse worker */
export function settledDocument(slot: string, text: string): Promise<MdDocument> {
  const client = markdownClient();
  const singleDollar = singleDollarFlag.get();
  const input: ParseInput = singleDollar
    ? { text, streaming: false, singleDollar }
    : { text, streaming: false };
  const cached = client.peek(input);

  if (cached) {
    return Promise.resolve(cached);
  }

  return new Promise((resolve, reject) => {
    const giveUp = (): void => {
      clearTimeout(timer);
      client.release(slot);
      reject(new Error(PREPARE_FAILED));
    };
    const timer = setTimeout(giveUp, PARSE_TIMEOUT_MS);

    client.render(
      slot,
      input,
      (parsed) => {
        clearTimeout(timer);
        client.release(slot);
        resolve(parsed.doc);
      },
      giveUp,
    );
  });
}

import type { ShareItem } from "../contract/transfer/share-contract.ts";
import type { MdDocument } from "../markdown/parse/markdown-tree.ts";
import { markdownClient } from "../markdown/blocks/use-parsed-markdown.ts";

export async function parseShareReplies(
  items: readonly ShareItem[],
  parse: (text: string) => Promise<MdDocument>,
  signal?: AbortSignal,
): Promise<ReadonlyMap<string, MdDocument>> {
  const replies = new Map<string, MdDocument>();

  for (const item of items) {
    signal?.throwIfAborted();

    if (item.kind === "reply" && !replies.has(item.text)) {
      replies.set(item.text, await parse(item.text));
    }
  }

  return replies;
}

export function parseShareReply(text: string, signal?: AbortSignal): Promise<MdDocument> {
  signal?.throwIfAborted();

  const client = markdownClient();
  const input = { text, streaming: false };
  const hit = client.peek(input);

  if (hit !== undefined) {
    return Promise.resolve(hit);
  }

  return new Promise((resolve, reject) => {
    const slot = `share:${crypto.randomUUID()}`;

    function cancel(): void {
      clearTimeout(timer);
      client.release(slot);
      reject(signal?.reason);
    }

    const timer = setTimeout(() => {
      signal?.removeEventListener("abort", cancel);
      client.release(slot);
      reject(new Error("The reply could not be prepared. Try again."));
    }, 11_000);

    signal?.addEventListener("abort", cancel, { once: true });

    try {
      client.render(slot, input, ({ doc }) => {
        clearTimeout(timer);
        signal?.removeEventListener("abort", cancel);
        client.release(slot);
        resolve(doc);
      });
    } catch (error) {
      clearTimeout(timer);
      signal?.removeEventListener("abort", cancel);
      client.release(slot);
      reject(error);
    }
  });
}

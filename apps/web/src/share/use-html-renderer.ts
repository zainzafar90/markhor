import { useEffect, useState } from "react";

import type { ShareItem } from "../contract/transfer/share-contract.ts";
import type { HtmlRenderer } from "./share-file.ts";
import { parseShareReplies, parseShareReply } from "./share-markdown.ts";

export async function loadHtmlRenderer(
  items: readonly ShareItem[],
  signal?: AbortSignal,
): Promise<HtmlRenderer> {
  const module = await import("./share-html.ts");
  const replies = await parseShareReplies(items, (text) => parseShareReply(text, signal), signal);

  return (input) => module.renderShareHtml(input, replies);
}

export type RendererState =
  | { kind: "idle" }
  | { kind: "ready"; render: HtmlRenderer }
  | { kind: "failed"; message: string };

export function useHtmlRenderer(
  wanted: boolean,
  items: readonly ShareItem[] | null,
): RendererState {
  const [settled, setSettled] = useState<{
    items: readonly ShareItem[];
    state: RendererState;
  } | null>(null);

  useEffect(() => {
    if (!wanted || items === null) {
      return;
    }

    const controller = new AbortController();

    void loadHtmlRenderer(items, controller.signal).then(
      (render) => {
        if (!controller.signal.aborted) {
          setSettled({ items, state: { kind: "ready", render } });
        }
      },
      (error: unknown) => {
        if (!controller.signal.aborted) {
          setSettled({
            items,
            state: {
              kind: "failed",
              message: `The page builder could not load (${error instanceof Error ? error.message : "unknown error"}).`,
            },
          });
        }
      },
    );

    return () => controller.abort();
  }, [wanted, items]);

  return settled?.items === items ? settled.state : { kind: "idle" };
}

import { useEffect, useState } from "react";

import type { ShareItem } from "../contract/transfer/share-contract.ts";
import type { HtmlRenderer } from "./share-file.ts";
import { loadShareImages, type ImageFetch } from "./image/share-images.ts";
import { parseShareReplies, parseShareReply } from "./share-markdown.ts";

export async function loadHtmlRenderer(
  items: readonly ShareItem[],
  fetchImage: ImageFetch | null,
  signal?: AbortSignal,
): Promise<HtmlRenderer> {
  const module = await import("./share-html.ts");
  const replies = await parseShareReplies(items, (text) => parseShareReply(text, signal), signal);
  const images = fetchImage === null ? new Map() : await loadShareImages(items, fetchImage, signal);

  return (input) => module.renderShareHtml(input, replies, images);
}

export type RendererState =
  | { kind: "idle" }
  | { kind: "ready"; render: HtmlRenderer }
  | { kind: "failed"; message: string };

export function useHtmlRenderer(
  wanted: boolean,
  items: readonly ShareItem[] | null,
  fetchImage: ImageFetch | null,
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

    void loadHtmlRenderer(items, fetchImage, controller.signal).then(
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
  }, [wanted, items, fetchImage]);

  return settled?.items === items ? settled.state : { kind: "idle" };
}

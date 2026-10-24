import type { Page, Response } from "playwright";

import type { BenchClient } from "./bench-browser.ts";
import { openChatInPage } from "./page-actions.ts";

export type OpenResult = {
  coldOpenMs: number;
  coldSwitchMs: number;
  warmSwitchMs: number[];
  firstPageBlocks: number;
  firstPageBytes: number;
};

export type FirstPage = { blocks: number; bytes: number };

function countBlocks(body: Buffer): number {
  const page: unknown = JSON.parse(body.toString("utf8"));

  if (typeof page === "object" && page !== null && "blocks" in page) {
    if (Array.isArray(page.blocks)) {
      return page.blocks.length;
    }
  }

  throw new Error("blocks reply has no blocks array");
}

/* resolves with the first latest-page reply for a chat */
export function captureFirstPage(page: Page, conversation: string): Promise<FirstPage> {
  const path = `/v1/conversations/${conversation}/blocks`;

  return new Promise((resolve, reject) => {
    const onResponse = (response: Response): void => {
      const url = new URL(response.url());

      if (url.pathname !== path || url.searchParams.has("before")) {
        return;
      }

      page.off("response", onResponse);
      response
        .body()
        .then((body) => resolve({ blocks: countBlocks(body), bytes: body.byteLength }), reject);
    };

    page.on("response", onResponse);
  });
}

/* S1: cold open, one cold switch, then warm switches */
export async function runOpen(
  client: BenchClient,
  firstPage: Promise<FirstPage>,
  titles: [string, string],
  switches: number,
): Promise<OpenResult> {
  const { page } = client;
  const coldOpenMs = await page.evaluate(openChatInPage, { title: titles[0], click: false });
  const first = await firstPage;
  const coldSwitchMs = await page.evaluate(openChatInPage, { title: titles[1], click: true });
  const warmSwitchMs: number[] = [];

  for (let index = 0; index < switches; index += 1) {
    const title = titles[index % 2] ?? titles[0];

    warmSwitchMs.push(await page.evaluate(openChatInPage, { title, click: true }));
  }

  return {
    coldOpenMs,
    coldSwitchMs,
    warmSwitchMs,
    firstPageBlocks: first.blocks,
    firstPageBytes: first.bytes,
  };
}

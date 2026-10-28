import type { SaveBase } from "./file-editor-model.ts";

export type Draft = { text: string; baseHash: string; savedAt: number };

export type DraftPort = {
  keys(): Promise<string[]>;
  read(key: string): Promise<Draft | null>;
  write(key: string, draft: Draft): Promise<void>;
  remove(key: string): Promise<void>;
};

export type DraftOffer = { draft: Draft; fileChanged: boolean };

export function draftKey(envKey: string, conversationId: string, path: string): string {
  return JSON.stringify([envKey, conversationId, path]);
}

export function draftKeyServer(key: string): string | null {
  try {
    const parsed: unknown = JSON.parse(key);

    return Array.isArray(parsed) && typeof parsed[0] === "string" ? parsed[0] : null;
  } catch {
    return null;
  }
}

export async function keepDraft(
  port: DraftPort,
  key: string,
  draft: Draft,
  base: SaveBase,
  wrote: boolean,
): Promise<void> {
  if (draft.text === base.text) {
    /* a clean tab must not erase another tab's draft */
    if (wrote) {
      await port.remove(key);
    }

    return;
  }

  await port.write(key, draft);
}

export function draftOffer(draft: Draft | null, disk: SaveBase): DraftOffer | null {
  if (draft === null || draft.text === disk.text) {
    return null;
  }

  return { draft, fileChanged: draft.baseHash !== disk.hash };
}

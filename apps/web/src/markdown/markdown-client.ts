import { createMarkdownCache, type MarkdownCache } from "./markdown-cache.ts";
import type { MdDocument } from "./markdown-tree.ts";
import type { WorkerLink } from "./markdown-worker-link.ts";

export const STREAM_THROTTLE_MS = 50;

export type ParsedMarkdown = { doc: MdDocument; text: string };

export type DeliverParsed = (parsed: ParsedMarkdown) => void;

export type MarkdownClient = {
  peek(text: string): MdDocument | undefined;
  render(slot: string, text: string, deliver: DeliverParsed): void;
  release(slot: string): void;
};

export type MarkdownClientOptions = {
  link: WorkerLink;
  cache?: MarkdownCache;
  throttleMs?: number;
};

type Slot = {
  deliver: DeliverParsed;
  latest: string;
  queued: string | null;
  busy: boolean;
  timer: ReturnType<typeof setTimeout> | null;
  sentAt: number;
  shown: string | null;
};

/* useful only if newer than shown and extended by latest */
function isStale(slot: Slot, text: string): boolean {
  if (!slot.latest.startsWith(text)) {
    return true;
  }

  return slot.shown !== null && slot.shown.length >= text.length;
}

export function createMarkdownClient(options: MarkdownClientOptions): MarkdownClient {
  const cache = options.cache ?? createMarkdownCache();
  const throttleMs = options.throttleMs ?? STREAM_THROTTLE_MS;
  const slots = new Map<string, Slot>();

  function show(slot: Slot, text: string, doc: MdDocument): void {
    /* a streamed prefix is never asked for again */
    if (slot.shown !== null && slot.shown !== text) {
      cache.delete(slot.shown);
    }

    slot.shown = text;
    slot.deliver({ doc, text });
  }

  function send(key: string, slot: Slot): void {
    const text = slot.queued;

    slot.timer = null;

    if (text === null) {
      return;
    }

    slot.queued = null;
    slot.busy = true;
    slot.sentAt = Date.now();
    options.link.parse(text, (outcome) => {
      const live = slots.get(key) === slot;
      const useful = outcome.kind === "parsed" && (!live || !isStale(slot, text));

      if (useful) {
        cache.put(text, outcome.doc, outcome.bytes, key);
      }

      if (!live) {
        return;
      }

      slot.busy = false;

      if (useful) {
        show(slot, text, outcome.doc);
      }

      schedule(key, slot);
    });
  }

  function schedule(key: string, slot: Slot): void {
    if (slot.busy || slot.timer !== null || slot.queued === null) {
      return;
    }

    const wait = slot.sentAt + throttleMs - Date.now();

    if (wait <= 0) {
      send(key, slot);
      return;
    }

    slot.timer = setTimeout(() => send(key, slot), wait);
  }

  return {
    peek: (text) => cache.get(text),
    render(key, text, deliver) {
      const hit = cache.get(text);
      const slot = slots.get(key) ?? {
        deliver,
        latest: text,
        queued: null,
        busy: false,
        timer: null,
        sentAt: Number.NEGATIVE_INFINITY,
        shown: null,
      };

      slots.set(key, slot);
      slot.deliver = deliver;
      slot.latest = text;

      if (slot.shown !== null && !text.startsWith(slot.shown)) {
        slot.shown = null;
      }

      if (hit) {
        slot.queued = null;
        show(slot, text, hit);
        return;
      }

      slot.queued = text;
      schedule(key, slot);
    },
    release(key) {
      const slot = slots.get(key);

      if (slot?.timer) {
        clearTimeout(slot.timer);
      }

      slots.delete(key);
    },
  };
}

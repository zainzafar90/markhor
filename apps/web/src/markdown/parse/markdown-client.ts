import { createMarkdownCache, sameInput, type MarkdownCache } from "./markdown-cache.ts";
import type { ParseInput } from "./markdown-protocol.ts";
import type { MdDocument } from "./markdown-tree.ts";
import type { ParseOutcome, WorkerLink } from "./markdown-worker-link.ts";

export const STREAM_THROTTLE_MS = 50;

export type ParsedMarkdown = ParseInput & { doc: MdDocument };

type DeliverParsed = (parsed: ParsedMarkdown) => void;

type ReportFailure = (message: string) => void;

export type MarkdownClient = {
  peek(input: ParseInput): MdDocument | undefined;
  render(slot: string, input: ParseInput, deliver: DeliverParsed, fail?: ReportFailure): void;
  release(slot: string): void;
};

type MarkdownClientOptions = {
  link: WorkerLink;
  cache?: MarkdownCache;
  throttleMs?: number;
};

type Slot = {
  deliver: DeliverParsed;
  fail: ReportFailure | undefined;
  latest: ParseInput;
  queued: ParseInput | null;
  busy: boolean;
  timer: ReturnType<typeof setTimeout> | null;
  sentAt: number;
  shown: ParseInput | null;
};

/* a finished parse outranks the streamed one */
function rank(input: ParseInput): number {
  return input.text.length * 2 + (input.streaming ? 0 : 1);
}

/* useful if newer than shown, extended by latest */
function isStale(slot: Slot, input: ParseInput): boolean {
  if (!slot.latest.text.startsWith(input.text)) {
    return true;
  }

  if ((slot.latest.singleDollar ?? false) !== (input.singleDollar ?? false)) {
    return true;
  }

  return slot.shown !== null && rank(slot.shown) >= rank(input);
}

export function createMarkdownClient(options: MarkdownClientOptions): MarkdownClient {
  const cache = options.cache ?? createMarkdownCache();
  const throttleMs = options.throttleMs ?? STREAM_THROTTLE_MS;
  const slots = new Map<string, Slot>();

  function show(slot: Slot, input: ParseInput, doc: MdDocument): void {
    /* a streamed prefix is never asked for again */
    const previous = slot.shown;

    if (previous !== null && !sameInput(previous, input)) {
      cache.delete(previous);
    }

    slot.shown = input;
    slot.deliver({ ...input, doc });
  }

  function send(key: string, slot: Slot): void {
    const input = slot.queued;

    slot.timer = null;

    if (input === null) {
      return;
    }

    slot.queued = null;
    slot.busy = true;
    slot.sentAt = Date.now();
    options.link.parse(input, (outcome) => answered(key, slot, input, outcome), { key });
  }

  function answered(key: string, slot: Slot, input: ParseInput, outcome: ParseOutcome): void {
    const live = slots.get(key) === slot;
    const useful = outcome.kind === "parsed" && (!live || !isStale(slot, input));

    if (useful) {
      cache.put(input, outcome.doc, outcome.bytes, key);
    }

    if (!live) {
      return;
    }

    slot.busy = false;

    if (useful) {
      show(slot, input, outcome.doc);
    }

    if (outcome.kind === "failed") {
      slot.fail?.(outcome.message);
    }

    schedule(key, slot);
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
    peek: (input) => cache.get(input),
    render(key, input, deliver, fail) {
      const hit = cache.get(input);
      const slot = slots.get(key) ?? {
        deliver,
        fail,
        latest: input,
        queued: null,
        busy: false,
        timer: null,
        sentAt: Number.NEGATIVE_INFINITY,
        shown: null,
      };

      slots.set(key, slot);
      slot.deliver = deliver;
      slot.fail = fail;
      slot.latest = input;

      /* another math setting parses afresh */
      const reset =
        slot.shown !== null && (slot.shown.singleDollar ?? false) !== (input.singleDollar ?? false);

      if (slot.shown !== null && (reset || !input.text.startsWith(slot.shown.text))) {
        slot.shown = null;
      }

      if (hit) {
        slot.queued = null;
        show(slot, input, hit);
        return;
      }

      slot.queued = input;
      schedule(key, slot);
    },
    release(key) {
      const slot = slots.get(key);

      if (slot?.timer) {
        clearTimeout(slot.timer);
      }

      slots.delete(key);
      options.link.forget?.(key);
    },
  };
}

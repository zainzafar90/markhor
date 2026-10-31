import type { BlockIndex } from "../transcript/store/transcript-blocks.ts";
import type { ReadOwner } from "./voice-reader-types.ts";

/* a shell program owns Escape there */
const TERMINAL = ".terminal-surface";

const ESCAPE_OWNER = 'dialog[open], [popover]:popover-open, [role="menu"], [role="listbox"]';

export type WatchInput = {
  owner: ReadOwner;
  blocks: Pick<BlockIndex, "newestUserOrdinal" | "subscribeAny">;
  target: EventTarget;
  /* the chat on screen; null under another view */
  chatOnScreen(): string | null;
  stop(): void;
};

function ownsEscape(target: unknown): boolean {
  if (typeof target !== "object" || target === null) {
    return false;
  }

  const closest: unknown = Reflect.get(target, "closest");

  return (
    typeof closest === "function" &&
    Reflect.apply(closest, target, [`${TERMINAL}, ${ESCAPE_OWNER}`]) !== null
  );
}

function isEscape(event: Event): boolean {
  return (
    Reflect.get(event, "key") === "Escape" &&
    !event.defaultPrevented &&
    Reflect.get(event, "isComposing") !== true &&
    !ownsEscape(event.target)
  );
}

/* Esc, leaving the chat or sending ends a reading; returns the unwatch */
export function watchReading(input: WatchInput): () => void {
  const { owner, blocks, target } = input;
  const sentBefore = blocks.newestUserOrdinal();
  const onKey = (event: Event): void => {
    if (isEscape(event)) {
      input.stop();
    }
  };
  const onNavigate = (): void => {
    if (input.chatOnScreen() !== owner.conversationId) {
      input.stop();
    }
  };
  const stopBlocks = blocks.subscribeAny(() => {
    if (blocks.newestUserOrdinal() > sentBefore) {
      input.stop();
    }
  });

  target.addEventListener("keydown", onKey);
  target.addEventListener("popstate", onNavigate);

  return () => {
    target.removeEventListener("keydown", onKey);
    target.removeEventListener("popstate", onNavigate);
    stopBlocks();
  };
}

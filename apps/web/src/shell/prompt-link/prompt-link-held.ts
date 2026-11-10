import { useSyncExternalStore } from "react";

import { insertSaved } from "../../composer/composer-insert.ts";
import { openChatId } from "../../conversations/use-selected-conversation.ts";

type Held = { prompt: string; chat: string | null };

let held: Held | null = null;
const listeners = new Set<() => void>();

function hold(next: Held | null): void {
  held = next;
  listeners.forEach((listener) => listener());
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);

  return () => listeners.delete(listener);
}

/* the prompt stays held until the draft saves */
export function deliverPrompt(prompt: string, chat: string | null = openChatId()): void {
  const result = chat === null ? null : insertSaved(chat, prompt);

  if (result?.kind === "inserted") {
    hold(null);
    return;
  }

  console.warn("could not prefill the new chat", result?.kind === "failed" ? result.error : "");
  hold({ prompt, chat });
}

export function dismissHeldPrompt(): void {
  hold(null);
}

export function retryHeldPrompt(): void {
  if (held !== null) {
    deliverPrompt(held.prompt, held.chat ?? openChatId());
  }
}

export function useHeldPrompt(): string | null {
  return useSyncExternalStore(subscribe, () => held?.prompt ?? null);
}

import { useSyncExternalStore } from "react";

import { insertSaved } from "../../composer/composer-insert.ts";
import { openChatId } from "../../conversations/use-selected-conversation.ts";

let held: string | null = null;
const listeners = new Set<() => void>();

function hold(prompt: string | null): void {
  held = prompt;
  listeners.forEach((listener) => listener());
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);

  return () => listeners.delete(listener);
}

/* the prompt stays held until the draft saves */
export function deliverPrompt(prompt: string): void {
  const chat = openChatId();
  const result = chat === null ? null : insertSaved(chat, prompt);

  if (result?.kind === "inserted") {
    hold(null);
    return;
  }

  console.warn("could not prefill the new chat", result?.kind === "failed" ? result.error : "");
  hold(prompt);
}

export function dismissHeldPrompt(): void {
  hold(null);
}

export function retryHeldPrompt(): void {
  if (held !== null) {
    deliverPrompt(held);
  }
}

export function useHeldPrompt(): string | null {
  return useSyncExternalStore(subscribe, () => held);
}

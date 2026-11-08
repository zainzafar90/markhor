import { createContext } from "react";

type Pending = { conversationId: string; text: string; queuedAt: number };

export type TerminalHandoff = {
  queue(conversationId: string, text: string, now: number): void;
  take(conversationId: string, now: number): string | null;
  subscribe(listener: () => void): () => void;
};

/* stale commands never paste later */
const EXPIRES_MS = 30_000;

export function createTerminalHandoff(expiresMs: number): TerminalHandoff {
  let pending: Pending | null = null;
  const listeners = new Set<() => void>();

  return {
    queue(conversationId, text, now) {
      pending = { conversationId, text: text.replace(/\n+$/, ""), queuedAt: now };

      for (const listener of listeners) {
        listener();
      }
    },
    take(conversationId, now) {
      const found = pending;

      if (found === null || found.conversationId !== conversationId) {
        return null;
      }

      pending = null;

      return now - found.queuedAt > expiresMs ? null : found.text;
    },
    subscribe(listener) {
      listeners.add(listener);

      return () => {
        listeners.delete(listener);
      };
    },
  };
}

export const terminalHandoff = createTerminalHandoff(EXPIRES_MS);

/* null where no terminal pane exists: no button */
export const OpenInTerminalContext = createContext<((code: string) => void) | null>(null);

/* unbracketed newlines would run each line */
export function handoffPaste(text: string, bracketed: boolean): string | null {
  return text.includes("\n") && !bracketed ? null : text;
}

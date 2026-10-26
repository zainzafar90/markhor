import { insertIntoComposer } from "../composer/composer-insert.ts";
import { planInsert, type Anchor } from "./dictation-insert.ts";
import { ADDED_AT_END, type Notice } from "./dictation-notice.ts";

/* what a take remembers from when it began */
export type TakeContext = { conversationId: string; anchor: Anchor };

/* the open composer, if one is still there */
export type DraftTarget = {
  conversationId: string;
  read(): string;
  set(text: string, caret: number): void;
  focus(): void;
};

/* gone composer falls back to saved draft */
export function deliverSpeech(
  done: { text: string; context: TakeContext },
  target: DraftTarget | null,
): Notice | null {
  const { conversationId, anchor } = done.context;

  if (target === null || target.conversationId !== conversationId) {
    insertIntoComposer(conversationId, done.text.trim());
    return null;
  }

  const plan = planInsert(anchor, target.read(), done.text);

  if (plan === null) {
    return null;
  }

  target.set(plan.text, plan.caret);
  target.focus();
  return plan.kind === "at-end" ? ADDED_AT_END : null;
}

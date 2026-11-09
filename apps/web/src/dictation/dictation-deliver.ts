import { updateComposer } from "../composer/composer-insert.ts";
import { planInsert, type Anchor } from "./dictation-insert.ts";
import { ADDED_AT_END, notSavedNotice, type Notice } from "./dictation-notice.ts";
import { keepRecovered } from "./recovery/dictation-recovery.ts";

/* what a take remembers from when it began */
export type TakeContext = { conversationId: string; anchor: Anchor };

/* the open composer, if one is still there */
export type DraftTarget = {
  conversationId: string;
  read(): string;
  set(text: string, caret: number): void;
  focus(): void;
};

/* focus returns only if nothing else took it */
export function mayRefocus(
  active: EventTarget | null,
  input: EventTarget | null,
  body: EventTarget | null,
): boolean {
  return active === null || active === body || active === input;
}

/* draft takes it at the captured spot */
function saveToDraft(text: string, context: TakeContext): Notice | null {
  try {
    updateComposer(context.conversationId, (draft) => {
      return planInsert(context.anchor, draft, text)?.text ?? draft;
    });
    return null;
  } catch (error) {
    console.error("markhor: dictated text not saved", error);
    const notice = notSavedNotice(text.trim());

    keepRecovered(context.conversationId, notice);
    return notice;
  }
}

/* gone composer falls back to saved draft */
export function deliverSpeech(
  done: { text: string; context: TakeContext },
  target: DraftTarget | null,
): Notice | null {
  const { conversationId, anchor } = done.context;

  if (target === null || target.conversationId !== conversationId) {
    return saveToDraft(done.text, done.context);
  }

  const plan = planInsert(anchor, target.read(), done.text);

  if (plan === null) {
    return null;
  }

  target.set(plan.text, plan.caret);
  target.focus();
  return plan.kind === "at-end" ? ADDED_AT_END : null;
}

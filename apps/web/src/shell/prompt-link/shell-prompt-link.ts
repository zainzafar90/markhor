import { useEffect } from "react";

import { updateComposer, withSnippet } from "../../composer/composer-insert.ts";
import { openChatId } from "../../conversations/use-selected-conversation.ts";
import { useLatest } from "../../ui/use-latest.ts";
import { shellGlobal } from "../shell-global.ts";

const EVENT = "markhor:new-chat-prompt";

/* desktop holds the text of a markhor://new link */
export function takeShellPrompt(): string | null {
  const shell = shellGlobal();
  const take: unknown =
    typeof shell === "object" && shell !== null ? Reflect.get(shell, "takePrompt") : undefined;

  if (typeof take !== "function") {
    return null;
  }

  const prompt: unknown = Reflect.apply(take, shell, []);

  return typeof prompt === "string" && prompt !== "" ? prompt : null;
}

function prefill(prompt: string): void {
  const chat = openChatId();

  if (chat === null) {
    return;
  }

  try {
    updateComposer(chat, (now) => withSnippet(now, prompt));
  } catch (error) {
    console.warn("could not prefill the new chat", error);
  }
}

/* prefills a new chat, never sends */
export function useShellPrompt(createChat: () => void): void {
  const latest = useLatest(createChat);

  useEffect(() => {
    const run = (): void => {
      const prompt = takeShellPrompt();

      if (prompt !== null) {
        latest.current();
        prefill(prompt);
      }
    };

    run();
    window.addEventListener(EVENT, run);

    return () => window.removeEventListener(EVENT, run);
  }, [latest]);
}

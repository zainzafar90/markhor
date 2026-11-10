import { useEffect } from "react";

import { useLatest } from "../../ui/use-latest.ts";
import { deliverPrompt } from "./prompt-link-held.ts";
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

/* prefills a new chat, never sends */
export function useShellPrompt(createChat: () => void): void {
  const latest = useLatest(createChat);

  useEffect(() => {
    const run = (): void => {
      const prompt = takeShellPrompt();

      if (prompt !== null) {
        latest.current();
        deliverPrompt(prompt);
      }
    };

    run();
    window.addEventListener(EVENT, run);

    return () => window.removeEventListener(EVENT, run);
  }, [latest]);
}

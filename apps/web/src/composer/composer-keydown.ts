import type { KeyboardEvent } from "react";

import type { SendKey } from "../feel/feel-send-key.ts";
import type { Bindings } from "../shortcuts/shortcut-actions.ts";
import { composerChords, keyIntent } from "./composer-keys.ts";
import type { PromptHistory } from "./history/use-prompt-history.ts";
import type { ComposerMenu } from "./menu/use-composer-menu.ts";
import type { ComposerText } from "./use-composer-text.ts";

export type KeyDeps = {
  sendKey: SendKey;
  draft: ComposerText;
  menu: ComposerMenu;
  history: PromptHistory;
  bindings: Bindings;
  /* other: Mod+Enter flips queue and steer */
  send(other: boolean): void;
  stash(): void;
  running: boolean;
  stop(): void;
};

/* 229: Safari's keyCode while an IME composes */
const IME_KEY_CODE = 229;

function recall(deps: KeyDeps, direction: "back" | "forward"): boolean {
  deps.history.step(direction, deps.draft.restoreText);
  return true;
}

export function composerKeyDown(
  deps: KeyDeps,
): (event: KeyboardEvent<HTMLTextAreaElement>) => void {
  return (event) => {
    const box = event.currentTarget;
    const intent = keyIntent(
      {
        key: event.key,
        code: event.code,
        shift: event.shiftKey,
        alt: event.altKey,
        ctrl: event.ctrlKey,
        meta: event.metaKey,
        composing: event.nativeEvent.isComposing || event.keyCode === IME_KEY_CODE,
        defaultPrevented: event.defaultPrevented,
      },
      {
        menuOpen: deps.menu.open,
        menuShown: deps.menu.visible,
        running: deps.running,
        sendKey: deps.sendKey,
        canRecall: (direction) => deps.history.canRecall(direction, box),
        ...composerChords(deps.bindings),
      },
    );
    const handled = (): void => event.preventDefault();

    switch (intent) {
      case "ime":
      case "none": {
        return;
      }
      case "menu-next":
      case "menu-prev": {
        handled();
        deps.menu.move(intent === "menu-next" ? 1 : -1);
        return;
      }
      case "menu-pick": {
        handled();
        deps.menu.pick();
        return;
      }
      case "menu-close": {
        handled();
        event.stopPropagation();
        deps.menu.close();
        return;
      }
      case "recall-back":
      case "recall-forward": {
        if (recall(deps, intent === "recall-back" ? "back" : "forward")) {
          handled();
        }
        return;
      }
      case "stash": {
        handled();
        deps.stash();
        return;
      }
      case "stop": {
        handled();
        deps.stop();
        return;
      }
      case "send":
      case "send-other": {
        handled();
        deps.send(intent === "send-other");
      }
    }
  };
}

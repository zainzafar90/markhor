import type { SendKey } from "../feel/feel-send-key.ts";
import { slotAction, type Bindings } from "../shortcuts/shortcut-actions.ts";
import type { Combo } from "../shortcuts/shortcut-combo.ts";
import { combosOf, matchesCombo, type MatchEvent } from "../shortcuts/shortcut-match.ts";

export type KeyInput = {
  key: string;
  code?: string;
  shift: boolean;
  alt: boolean;
  ctrl: boolean;
  meta: boolean;
  /* isComposing or keyCode 229 */
  composing: boolean;
  defaultPrevented?: boolean;
};

type KeyIntent =
  | "ime"
  | "menu-next"
  | "menu-prev"
  | "menu-pick"
  | "menu-close"
  | "recall-back"
  | "recall-forward"
  | "stash"
  | "send"
  | "send-other"
  | "stop"
  | "none";

export type Chords = { flip: readonly Combo[]; stash: Combo | null; claimed: readonly Combo[] };

export type KeyContext = Chords & {
  /* rows to pick from */
  menuOpen: boolean;
  /* rows or only a note: Escape closes it */
  menuShown: boolean;
  /* a run is active; absent counts as idle */
  running?: boolean;
  /* absent counts as Enter */
  sendKey?: SendKey;
  /* asked lazily: it measures the caret */
  canRecall(direction: "back" | "forward"): boolean;
};

const chordsCache = new WeakMap<Bindings, Chords>();

/* bindings replaced, never edited; object is the key */
export function composerChords(bindings: Bindings): Chords {
  const known = chordsCache.get(bindings);

  if (known !== undefined) {
    return known;
  }

  const chords = readChords(bindings);

  chordsCache.set(bindings, chords);

  return chords;
}

function readChords(bindings: Bindings): Chords {
  return {
    flip: combosOf("composer.flip", bindings),
    stash: bindings.get("composer.stash") ?? null,
    claimed: [...bindings].flatMap(([id, combo]) => {
      const action = slotAction(id);
      const scope = action?.scope;

      return combo &&
        action?.id !== "composer.flip" &&
        action?.id !== "composer.stash" &&
        (scope === "global" || scope === "composer")
        ? [combo]
        : [];
    }),
  };
}

export function matchEventOf(input: KeyInput): MatchEvent {
  return {
    key: input.key,
    code: input.code,
    shiftKey: input.shift,
    altKey: input.alt,
    ctrlKey: input.ctrl,
    metaKey: input.meta,
  };
}

function matches(input: KeyInput, combo: Combo | null): boolean {
  return matchesCombo(matchEventOf(input), combo);
}

function isModEnter(input: KeyInput): boolean {
  return input.key === "Enter" && !input.shift && !input.alt && (input.ctrl || input.meta);
}

function isModShiftEnter(input: KeyInput): boolean {
  return input.key === "Enter" && input.shift && !input.alt && (input.ctrl || input.meta);
}

function menuIntent(input: KeyInput, plain: boolean): KeyIntent {
  if (input.key === "Escape") {
    return "menu-close";
  }

  if (input.key === "Enter" && !input.shift) {
    return "menu-pick";
  }

  if (!plain) {
    return "none";
  }

  switch (input.key) {
    case "ArrowDown": {
      return "menu-next";
    }
    case "ArrowUp": {
      return "menu-prev";
    }
    case "Enter":
    case "Tab": {
      return "menu-pick";
    }
    default: {
      return "none";
    }
  }
}

/* the IME owns every key while composing */
export function keyIntent(input: KeyInput, context: KeyContext): KeyIntent {
  if (input.defaultPrevented) {
    return "none";
  }

  if (input.composing) {
    return "ime";
  }

  const plain = !input.shift && !input.alt && !input.ctrl && !input.meta;

  if (context.menuShown && input.key === "Escape") {
    return "menu-close";
  }

  if (context.menuOpen) {
    const intent = menuIntent(input, plain);

    if (intent !== "none") {
      return intent;
    }
  }

  /* a fixed key, never rebindable */
  if (plain && input.key === "Escape" && context.running === true) {
    return "stop";
  }

  if (matches(input, context.stash)) {
    return "stash";
  }

  /* chosen send chord ignores flip */
  if (context.sendKey === "mod-enter" && isModEnter(input)) {
    return "send";
  }

  if (context.flip.some((combo) => matches(input, combo))) {
    return "send-other";
  }

  if (context.claimed.some((combo) => matches(input, combo))) {
    return "none";
  }

  if (input.key === "Enter" && !input.shift && context.sendKey !== "mod-enter") {
    return "send";
  }

  /* Mod+Shift+Enter: the default send when Mod+Enter flips */
  if (context.sendKey === "mod-enter" && isModShiftEnter(input)) {
    return "send";
  }

  if (plain && input.key === "ArrowUp" && context.canRecall("back")) {
    return "recall-back";
  }

  if (plain && input.key === "ArrowDown" && context.canRecall("forward")) {
    return "recall-forward";
  }

  return "none";
}

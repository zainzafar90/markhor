export type KeyInput = {
  key: string;
  shift: boolean;
  alt: boolean;
  ctrl: boolean;
  meta: boolean;
  /* isComposing or keyCode 229 */
  composing: boolean;
};

export type KeyIntent =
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
  | "none";

export type KeyContext = {
  /* rows to pick from */
  menuOpen: boolean;
  /* rows or only a note: Escape closes it */
  menuShown: boolean;
  /* asked lazily: it measures the caret */
  canRecall(direction: "back" | "forward"): boolean;
};

/* steer instead of queue, or back */
export function isModEnter(input: KeyInput): boolean {
  return input.key === "Enter" && !input.shift && !input.alt && (input.meta || input.ctrl);
}

function menuIntent(input: KeyInput, plain: boolean): KeyIntent {
  if (input.key === "Escape") {
    return "menu-close";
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

  if ((input.meta || input.ctrl) && !input.alt && !input.shift && input.key.toLowerCase() === "s") {
    return "stash";
  }

  if (isModEnter(input)) {
    return "send-other";
  }

  if (input.key === "Enter" && !input.shift) {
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

export type DeckKey = Pick<
  KeyboardEvent,
  | "key"
  | "defaultPrevented"
  | "repeat"
  | "isComposing"
  | "metaKey"
  | "ctrlKey"
  | "altKey"
  | "shiftKey"
>;

export function cardDecision(
  event: DeckKey,
  scope: { focused: boolean; typing: boolean; busy: boolean },
): "allow" | "deny" | null {
  if (
    !scope.focused ||
    scope.busy ||
    scope.typing ||
    event.defaultPrevented ||
    event.repeat ||
    event.isComposing ||
    event.metaKey ||
    event.ctrlKey ||
    event.altKey ||
    event.shiftKey
  ) {
    return null;
  }

  const key = event.key.toLowerCase();

  if (key === "y") {
    return "allow";
  }

  return key === "n" ? "deny" : null;
}

export type PeekAction = "open" | "beside" | "shelve" | "close" | "yes" | "no";

export function peekAction(
  event: DeckKey,
  mac: boolean,
  scope: { peek: boolean; card: boolean; typing: boolean },
): PeekAction | null {
  if (
    (!scope.peek && !scope.card) ||
    event.defaultPrevented ||
    event.repeat ||
    event.isComposing ||
    event.altKey ||
    event.shiftKey
  ) {
    return null;
  }

  const mod = event.metaKey || event.ctrlKey;

  if (mod) {
    if (event.metaKey !== mac || event.ctrlKey === mac) {
      return null;
    }

    switch (event.key.toLowerCase()) {
      case "o": {
        return "open";
      }
      case "\\": {
        return "beside";
      }
      case "e": {
        return "shelve";
      }
      default: {
        return null;
      }
    }
  }

  if (event.key === "Escape") {
    return "close";
  }

  if (!scope.peek || scope.typing) {
    return null;
  }

  const decision = cardDecision(event, { focused: true, typing: false, busy: false });

  if (decision === "allow") {
    return "yes";
  }

  return decision === "deny" ? "no" : null;
}

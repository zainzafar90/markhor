/* ported from T3 Code (MIT): packages/shared/src/keybindings.ts */
import { scriptAction } from "../scripts/hotkey/shortcut-script-action.ts";
import { parseCombo, sameCombo, type Combo, type Platform } from "./shortcut-combo.ts";

export type Scope = "global" | "composer" | "terminal" | "editor" | "palette";

export type Group =
  | "Chats"
  | "Composer"
  | "Search"
  | "Panels"
  | "Voice"
  | "Desktop app"
  | "Scripts";

type Digit = "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9";

export type ActionId =
  | "chat.new"
  | "chat.recent.next"
  | "chat.recent.previous"
  | "chat.above"
  | "chat.below"
  | "chat.next-up"
  | `chat.jump.${Digit}`
  | "palette.open"
  | "find.chat"
  | "search.project"
  | "composer.flip"
  | "composer.stash"
  | "composer.mode"
  | "editor.save"
  | "dictation.hold"
  | "voice.mode"
  | "panel.details"
  | "panel.reopen"
  | "panel.terminal"
  | "panel.diff"
  | "panel.preview"
  | "panel.files"
  | "settings.open"
  | "usage.island"
  | "deck.wall"
  | "nav.back"
  | "nav.forward"
  | "sidebar.toggle"
  | `script.${string}`;

export type Action = {
  id: ActionId;
  label: string;
  group: Group;
  scope: Scope;
  /* press and release, not a single press */
  hold: boolean;
  /* mod is command on a mac */
  fallback: string;
  /* where the mac key clashes off a mac */
  fallbackOther?: string;
  /* second default; dropped if same as first */
  second?: string;
};

/* up to two combos per action */
export type SlotId = ActionId | `${ActionId}#2`;

/* a missing slot is unassigned */
export type Bindings = ReadonlyMap<SlotId, Combo | null>;

const DIGITS: readonly Digit[] = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];

function press(id: ActionId, label: string, group: Group, scope: Scope, fallback: string): Action {
  return { id, label, group, scope, hold: false, fallback };
}

const JUMPS: readonly Action[] = DIGITS.map((digit): Action =>
  press(`chat.jump.${digit}`, `Chat ${digit}`, "Chats", "global", `Mod+${digit}`),
);

/* one row per key a Markhor handler owns */
export const ACTIONS: readonly Action[] = [
  press("chat.new", "New chat", "Chats", "global", "Mod+N"),
  press("chat.recent.next", "Next recent chat", "Chats", "global", "Ctrl+Tab"),
  press("chat.recent.previous", "Previous recent chat", "Chats", "global", "Ctrl+Shift+Tab"),
  press("chat.above", "Chat above", "Chats", "global", "Mod+ArrowUp"),
  press("chat.below", "Chat below", "Chats", "global", "Mod+ArrowDown"),
  press("chat.next-up", "Next up", "Chats", "global", "Mod+J"),
  ...JUMPS,
  press("palette.open", "Command palette", "Search", "global", "Mod+K"),
  press("find.chat", "Find in chat", "Search", "global", "Mod+F"),
  press("search.project", "Search project", "Search", "global", "Mod+Shift+F"),
  {
    ...press("composer.flip", "Flip queue and steer", "Composer", "composer", "Mod+Enter"),
    second: "Ctrl+Enter",
  },
  press("composer.stash", "Stash draft", "Composer", "composer", "Mod+S"),
  {
    ...press("composer.mode", "Permission mode", "Composer", "global", "Mod+Shift+A"),
    fallbackOther: "Mod+Alt+A",
  },
  press("editor.save", "Save file", "Panels", "editor", "Mod+S"),
  {
    ...press("dictation.hold", "Hold to dictate", "Voice", "composer", "Mod+Shift+Space"),
    hold: true,
  },
  press("voice.mode", "Voice mode", "Voice", "global", "Mod+Shift+U"),
  press("panel.details", "Details panel", "Panels", "global", "Mod+I"),
  press("panel.reopen", "Reopen closed panel", "Panels", "global", "Mod+Alt+R"),
  press("panel.terminal", "Toggle terminal", "Panels", "global", "Ctrl+Backquote"),
  press("panel.diff", "Toggle diff", "Panels", "global", "Mod+Alt+C"),
  press("panel.preview", "Toggle preview", "Panels", "global", "Mod+Alt+P"),
  press("panel.files", "Toggle files", "Panels", "global", "Mod+Alt+E"),
  press("settings.open", "Settings", "Panels", "global", "Mod+Comma"),
  press("usage.island", "Usage island", "Panels", "global", "Mod+U"),
  press("deck.wall", "Deck wall", "Panels", "global", "Mod+Shift+D"),
  press("nav.back", "Back", "Desktop app", "global", "Mod+BracketLeft"),
  press("nav.forward", "Forward", "Desktop app", "global", "Mod+BracketRight"),
  {
    ...press("sidebar.toggle", "Toggle sidebar", "Desktop app", "global", "Mod+Ctrl+S"),
    fallbackOther: "Mod+Alt+B",
  },
];

/* global reaches every scope */
export function scopesOverlap(a: Scope, b: Scope): boolean {
  return a === b || a === "global" || b === "global";
}

export function actionById(id: string): Action | undefined {
  return ACTIONS.find((action) => action.id === id) ?? scriptAction(id);
}

const SECOND = "#2";

const ONE_KEY: ReadonlySet<ActionId> = new Set<ActionId>([
  "chat.recent.next",
  "chat.recent.previous",
  "composer.stash",
  "dictation.hold",
  "voice.mode",
]);

/* these handlers read the first combo only */
export function pairable(id: ActionId): boolean {
  return !ONE_KEY.has(id);
}

export function secondSlot(id: ActionId): SlotId {
  return `${id}${SECOND}`;
}

export function isSecond(slot: string): boolean {
  return slot.endsWith(SECOND);
}

export function slotAction(slot: string): Action | undefined {
  return actionById(isSecond(slot) ? slot.slice(0, -SECOND.length) : slot);
}

/* null when the id names no action */
export function toSlot(id: string): SlotId | null {
  return slotAction(id) === undefined ? null : (id as SlotId);
}

function parsedText(text: string, platform: Platform): Combo | null {
  const parsed = parseCombo(text, platform);

  return parsed.ok ? parsed.combo : null;
}

export function defaultCombo(action: Action, platform: Platform): Combo | null {
  return parsedText(
    platform === "other" ? (action.fallbackOther ?? action.fallback) : action.fallback,
    platform,
  );
}

/* null when absent or equal to first */
export function defaultSecond(action: Action, platform: Platform): Combo | null {
  const first = defaultCombo(action, platform);
  const second = action.second === undefined ? null : parsedText(action.second, platform);

  return first !== null && second !== null && sameCombo(first, second) ? null : second;
}

export function defaultBindings(platform: Platform): Bindings {
  const entries: [SlotId, Combo | null][] = [];

  for (const action of ACTIONS) {
    const second = defaultSecond(action, platform);

    entries.push([action.id, defaultCombo(action, platform)]);

    if (second !== null) {
      entries.push([secondSlot(action.id), second]);
    }
  }

  return new Map(entries);
}

import { paletteItem, type PaletteItem } from "./palette-item.ts";

/* actions that need an open chat */
export function chatActionItems(
  chatOpen: boolean,
  canReopen: boolean,
  sideOpen: boolean,
): PaletteItem[] {
  return [
    ...(sideOpen
      ? [
          paletteItem("action:close-side-chat", "Close side chat", [], {
            kind: "action",
            action: "close-side-chat",
          }),
        ]
      : []),
    paletteItem(
      "action:reopen-closed",
      "Reopen closed panel",
      [],
      { kind: "action", action: "reopen-closed" },
      {
        disabled: !canReopen,
        keywords: "undo close tab panel terminal diff files preview",
        hint: canReopen ? "" : "Nothing closed",
      },
    ),
    paletteItem(
      "action:switch-model",
      "Switch model…",
      [],
      { kind: "action", action: "switch-model" },
      {
        disabled: !chatOpen,
        keywords: "model change agent opus sonnet gpt",
        hint: chatOpen ? "" : "Open a chat first",
      },
    ),
    paletteItem(
      "action:switch-agent",
      "Switch agent…",
      [],
      { kind: "action", action: "switch-agent" },
      {
        disabled: !chatOpen,
        keywords: "agent change continue handoff hand over claude codex opencode fresh session",
        hint: chatOpen ? "" : "Open a chat first",
      },
    ),
    paletteItem(
      "action:find-in-chat",
      "Find in chat",
      [],
      { kind: "action", action: "find-in-chat" },
      {
        disabled: !chatOpen,
        keywords: "search find text match in this chat",
        hint: chatOpen ? "" : "Open a chat first",
      },
    ),
    paletteItem(
      "action:share-chat",
      "Share…",
      [],
      { kind: "action", action: "share-chat" },
      {
        disabled: !chatOpen,
        keywords: "share export markdown html file send copy download",
        hint: chatOpen ? "" : "Open a chat first",
      },
    ),
    paletteItem(
      "action:move-chat",
      "Move to…",
      [],
      { kind: "action", action: "move-chat" },
      {
        disabled: !chatOpen,
        keywords: "move chat machine mac vps laptop server transfer host another",
        hint: chatOpen ? "" : "Open a chat first",
      },
    ),
    paletteItem(
      "action:compact-context",
      "Compact context",
      [],
      { kind: "action", action: "compact-context" },
      {
        disabled: !chatOpen,
        keywords: "compact summarize context window tokens",
        hint: chatOpen ? "" : "Open a chat first",
      },
    ),
  ];
}

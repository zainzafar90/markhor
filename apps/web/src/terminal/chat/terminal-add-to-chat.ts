/* ported from T3 Code (MIT): apps/web/src/lib/terminalContext.ts */
import type { ReplyComment } from "../../reply-comments/reply-comment-format.ts";
import { terminalComment } from "../../reply-comments/terminal-comment.ts";

type TrayAdd =
  | { kind: "added" }
  | { kind: "full"; message: string }
  | { kind: "unsaved"; message: string };

export type TerminalTray = { add(conversationId: string, item: ReplyComment): Promise<TrayAdd> };

export type AddOutcome = { kind: "added" } | { kind: "refused"; message: string };

/* text stays in the tray until Send */
export async function addTerminalSelection(
  deps: { tray: TerminalTray; newId(): string },
  input: {
    conversationId: string;
    label: string;
    /* buffer lines, 1-based; null: no selection */
    rows: { from: number; to: number } | null;
    raw: string;
  },
): Promise<AddOutcome> {
  const item =
    input.rows === null
      ? null
      : terminalComment({
          id: deps.newId(),
          label: input.label,
          from: input.rows.from,
          to: input.rows.to,
          raw: input.raw,
        });

  if (item === null) {
    return { kind: "refused", message: "Select some terminal output first." };
  }

  const added = await deps.tray.add(input.conversationId, item);

  return added.kind === "added" ? added : { kind: "refused", message: added.message };
}

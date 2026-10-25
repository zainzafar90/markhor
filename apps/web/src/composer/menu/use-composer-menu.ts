import { useId, useState } from "react";

import { mentionInsert, type MentionEntry } from "../mention/mention-index.ts";
import { useMentionRows } from "../mention/use-mention-rows.ts";
import {
  slashInsert,
  slashItems,
  type SlashItem,
  type ZenroCommandId,
} from "../slash/slash-items.ts";
import { useAgentCommands } from "../slash/use-agent-commands.ts";
import type { ComposerTrigger } from "../trigger/composer-trigger.ts";
import type { ComposerText } from "../use-composer-text.ts";

export type MenuOption = {
  key: string;
  label: string;
  detail: string | null;
  tag: string | null;
  pick(): void;
};

export type ComposerMenu = {
  /* keys go to the menu only with options */
  open: boolean;
  visible: boolean;
  /* only a loading note: show it late */
  waiting: boolean;
  title: string;
  /* the typed query the rows answer */
  query: string;
  listId: string;
  options: readonly MenuOption[];
  note: string | null;
  active: number;
  optionId(index: number): string;
  move(delta: 1 | -1): void;
  pick(index?: number): void;
  close(): void;
};

export type MenuInputs = {
  draft: ComposerText;
  conversationId: string;
  /* changes when the chat moves folder */
  folder: string;
  offline: boolean;
  runZenro(id: ZenroCommandId): void;
};

function slashOption(item: SlashItem, trigger: ComposerTrigger, inputs: MenuInputs): MenuOption {
  const { draft } = inputs;

  if (item.kind === "zenro") {
    return {
      key: `zenro:${item.id}`,
      label: `/${item.name}`,
      detail: item.description,
      tag: "Zenro",
      pick() {
        draft.replace(trigger.start, trigger.end, "", false);
        inputs.runZenro(item.id);
      },
    };
  }

  return {
    key: `agent:${item.name}`,
    label: `/${item.name}`,
    detail: item.command.description,
    tag: item.command.kind === "skill" ? "Skill" : null,
    pick: () => draft.replace(trigger.start, trigger.end, slashInsert(item), false),
  };
}

function mentionOption(
  entry: MentionEntry,
  trigger: ComposerTrigger,
  draft: ComposerText,
): MenuOption {
  return {
    key: `path:${entry.path}`,
    label: entry.path,
    detail: null,
    tag: entry.folder ? "Folder" : null,
    pick: () => draft.replace(trigger.start, trigger.end, mentionInsert(entry), entry.folder),
  };
}

/* one menu for / and @; the textarea keeps focus */
export function useComposerMenu(inputs: MenuInputs): ComposerMenu {
  const { draft } = inputs;
  const trigger = draft.trigger;
  const listId = useId();
  const agent = useAgentCommands(inputs.conversationId, inputs.folder);
  const mentionQuery = trigger?.kind === "mention" ? trigger.query : null;
  const mention = useMentionRows(inputs.conversationId, mentionQuery, inputs.offline);
  const [highlight, setHighlight] = useState({ key: "", index: 0 });
  let options: MenuOption[] = [];
  let note: string | null = null;

  if (trigger?.kind === "slash") {
    options = slashItems(agent.commands, trigger.query, trigger.atStart).map((item) =>
      slashOption(item, trigger, inputs),
    );
    note = options.length > 0 || trigger.query === "" ? agent.note : null;
  } else if (trigger?.kind === "mention") {
    options = mention.entries.map((entry) => mentionOption(entry, trigger, draft));
    note = mention.note;
  }

  const key = trigger ? `${trigger.kind}:${trigger.start}:${trigger.query}` : "";
  const active = highlight.key === key ? Math.min(highlight.index, options.length - 1) : 0;

  return {
    open: options.length > 0,
    visible: trigger !== null && (options.length > 0 || note !== null),
    waiting: trigger?.kind === "mention" && mention.waiting && options.length === 0,
    title: trigger?.kind === "mention" ? "Files and folders" : "Commands",
    query: trigger?.query ?? "",
    listId,
    options,
    note,
    active,
    optionId: (index) => `${listId}-${index}`,
    move(delta) {
      const count = options.length;

      setHighlight({ key, index: count === 0 ? 0 : (active + delta + count) % count });
    },
    pick(index = active) {
      options[index]?.pick();
    },
    close: () => draft.dismiss(),
  };
}

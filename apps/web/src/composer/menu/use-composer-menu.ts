import { useId, useState } from "react";

import { fileDir, fileName } from "../../files/file-items.ts";
import { useFlag } from "../../markdown/rich/rich-flag-store.ts";
import type { PrListRow } from "../../contract/git/pull-request-list-contract.ts";
import { mentionInsert, type MentionEntry } from "../mention/mention-index.ts";
import { useMentionRows } from "../mention/use-mention-rows.ts";
import {
  slashInsert,
  slashItems,
  type SlashItem,
  type MarkhorCommandId,
} from "../slash/slash-items.ts";
import { prInsert } from "../pull/pr-items.ts";
import { usePrRows } from "../pull/use-pr-rows.ts";
import { menuCommands, slashHideSkillsFlag } from "../slash/slash-skills-pref.ts";
import { useAgentCommands } from "../slash/use-agent-commands.ts";
import type { ComposerTrigger } from "../trigger/composer-trigger.ts";
import type { ComposerText } from "../use-composer-text.ts";

type MenuOption = {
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

type MenuInputs = {
  draft: ComposerText;
  conversationId: string;
  /* changes when the chat moves folder */
  folder: string;
  projectId: string | null;
  offline: boolean;
  runMarkhor(id: MarkhorCommandId): void;
  planSupported: boolean;
};

function slashOption(item: SlashItem, trigger: ComposerTrigger, inputs: MenuInputs): MenuOption {
  const { draft } = inputs;

  if (item.kind === "markhor") {
    return {
      key: `markhor:${item.id}`,
      label: `/${item.name}`,
      detail: item.description,
      tag: "Markhor",
      pick() {
        draft.replace(trigger.start, trigger.end, "", false);
        inputs.runMarkhor(item.id);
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
  const path = entry.folder ? entry.path.slice(0, -1) : entry.path;

  /* name first, its folder dimmed after */
  return {
    key: `path:${entry.path}`,
    label: entry.folder ? `${fileName(path)}/` : fileName(path),
    detail: fileDir(path) || null,
    tag: entry.folder ? "Folder" : null,
    pick: () => draft.replace(trigger.start, trigger.end, mentionInsert(entry), entry.folder),
  };
}

function prOption(row: PrListRow, trigger: ComposerTrigger, draft: ComposerText): MenuOption {
  return {
    key: `pr:${row.number}`,
    label: `#${row.number} ${row.title}`,
    detail: row.head_branch,
    tag: row.draft ? "Draft" : null,
    pick: () => draft.replace(trigger.start, trigger.end, prInsert(row), false),
  };
}

function menuTitle(trigger: ComposerTrigger | null): string {
  if (trigger?.kind === "mention") {
    return "Files and folders";
  }

  if (trigger?.kind === "pr") {
    return "Pull requests";
  }

  return trigger?.kind === "skill" ? "Skills" : "Commands";
}

export function useComposerMenu(inputs: MenuInputs): ComposerMenu {
  const { draft } = inputs;
  const trigger = draft.trigger;
  const listId = useId();
  const agent = useAgentCommands(inputs.conversationId, inputs.folder);
  const commands = menuCommands(trigger?.kind, agent.commands, useFlag(slashHideSkillsFlag));
  const mentionQuery = trigger?.kind === "mention" ? trigger.query : null;
  const mention = useMentionRows(inputs.conversationId, mentionQuery, inputs.offline);
  const pr = usePrRows(
    inputs.projectId,
    trigger?.kind === "pr" ? trigger.query : null,
    inputs.offline,
  );
  /* keyed by row so late rows keep it */
  const [highlight, setHighlight] = useState({ key: "", option: "" });
  let options: MenuOption[] = [];
  let note: string | null = null;

  if (trigger?.kind === "slash") {
    options = slashItems(commands, trigger.query, trigger.atStart, inputs.planSupported).map(
      (item) => slashOption(item, trigger, inputs),
    );
    note = options.length > 0 || trigger.query === "" ? agent.note : null;
  } else if (trigger?.kind === "skill") {
    /* not at start: skills only */
    options = slashItems(commands, trigger.query, false).map((item) =>
      slashOption(item, trigger, inputs),
    );
  } else if (trigger?.kind === "mention") {
    options = mention.entries.map((entry) => mentionOption(entry, trigger, draft));
    note = mention.note;
  } else if (trigger?.kind === "pr") {
    options = pr.rows.map((row) => prOption(row, trigger, draft));
    note = pr.note;
  }

  const key = trigger ? `${trigger.kind}:${trigger.start}:${trigger.query}` : "";
  const kept = highlight.key === key ? options.findIndex((o) => o.key === highlight.option) : -1;
  const active = Math.max(kept, 0);

  return {
    open: options.length > 0,
    visible: trigger !== null && (options.length > 0 || note !== null),
    waiting:
      options.length === 0 &&
      ((trigger?.kind === "mention" && mention.waiting) || (trigger?.kind === "pr" && pr.waiting)),
    title: menuTitle(trigger),
    query: trigger?.query ?? "",
    listId,
    options,
    note,
    active,
    optionId: (index) => `${listId}-${index}`,
    move(delta) {
      const count = options.length;
      const next = options[(active + delta + count) % Math.max(count, 1)];

      setHighlight({ key, option: next?.key ?? "" });
    },
    pick(index = active) {
      options[index]?.pick();
    },
    close: () => draft.dismiss(),
  };
}

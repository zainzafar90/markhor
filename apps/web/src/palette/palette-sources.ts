import type { SearchHit, SearchHitKind } from "../contract/conversation/search-contract.ts";
import type { EnvSnapshot } from "../conversations/sidebar-chat-rows.ts";
import { serializeThemeChoice, type ThemeChoice } from "../theme/theme-choice.ts";
import type { Theme } from "../theme/theme-roles.ts";
import { paletteItem, type PaletteItem } from "./palette-item.ts";

type BranchLookup = (envKey: string, worktreeId: string) => string | null;

export function chatKey(envKey: string, conversationId: string): string {
  return `chat:${envKey}:${conversationId}`;
}

/* built once per index change, not per keystroke */
export function chatItems(envs: readonly EnvSnapshot[], branchOf: BranchLookup): PaletteItem[] {
  const multiEnv = envs.length > 1;

  return envs.flatMap((env) => {
    const projects = new Map((env.projects ?? []).map((each) => [each.project_id, each.name]));

    return (env.chats ?? [])
      .filter((chat) => !chat.archived)
      .map((chat) =>
        paletteItem(
          chatKey(env.key, chat.conversation_id),
          chat.title,
          [
            chat.project_id ? (projects.get(chat.project_id) ?? null) : null,
            chat.worktree_id ? branchOf(env.key, chat.worktree_id) : null,
            multiEnv ? env.label : null,
          ],
          { kind: "chat", envKey: env.key, conversationId: chat.conversation_id },
          { recency: Date.parse(chat.last_activity_at) || 0 },
        ),
      );
  });
}

export function projectItems(envs: readonly EnvSnapshot[]): PaletteItem[] {
  const multiEnv = envs.length > 1;

  return envs.flatMap((env) =>
    (env.projects ?? []).flatMap((project) => [
      paletteItem(
        `project:${env.key}:${project.project_id}`,
        project.name,
        [multiEnv ? env.label : null],
        { kind: "project", envKey: env.key, projectId: project.project_id },
        { keywords: project.path, hint: "New chat" },
      ),
      paletteItem(
        `project-worktree:${env.key}:${project.project_id}`,
        `${project.name} worktree`,
        [multiEnv ? env.label : null],
        { kind: "project", envKey: env.key, projectId: project.project_id, worktree: true },
        { keywords: project.path, hint: "New worktree chat" },
      ),
    ]),
  );
}

type ThemeRow = { choice: ThemeChoice; label: string; detail: string; swatch?: Theme };

const BASE_CHOICES: readonly ThemeRow[] = [
  { choice: { kind: "system" }, label: "System", detail: "Follows the OS" },
  { choice: { kind: "light" }, label: "Light", detail: "Markhor" },
  { choice: { kind: "dark" }, label: "Dark", detail: "Markhor" },
];

export function themeItems(named: readonly Theme[]): PaletteItem[] {
  const rows: ThemeRow[] = [
    ...BASE_CHOICES,
    ...named.map((theme): ThemeRow => ({
      choice: { kind: "named", name: theme.name },
      label: theme.label,
      detail: theme.name.startsWith("custom-") ? "Imported" : theme.scheme,
      swatch: theme,
    })),
  ];

  return rows.map((row) =>
    paletteItem(
      `theme:${serializeThemeChoice(row.choice)}`,
      row.label,
      [row.detail],
      { kind: "theme", choice: row.choice, swatch: row.swatch },
      { keywords: "theme" },
    ),
  );
}

const HIT_KIND: Record<SearchHitKind, string> = {
  user_text: "You",
  assistant_text: "Reply",
  tool: "Tool",
};

export function hitItems(
  hits: readonly SearchHit[],
  envKey: string,
  titleOf: (conversationId: string) => string | null,
): PaletteItem[] {
  return hits.map((hit) =>
    paletteItem(
      `hit:${hit.conversation_id}:${hit.block_id}`,
      hit.snippet,
      [titleOf(hit.conversation_id) ?? "Conversation", HIT_KIND[hit.kind]],
      { kind: "hit", envKey, hit },
    ),
  );
}

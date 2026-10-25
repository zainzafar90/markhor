import { frecencyScore } from "./palette-frecency.ts";
import type { PaletteItem, PaletteMenu, PaletteSection } from "./palette-item.ts";
import { FILE_LIMIT, recentFiles } from "../files/file-items.ts";
import { rankItems, type RankContext } from "./palette-rank.ts";

export type PaletteSources = {
  readonly actions: readonly PaletteItem[];
  readonly chats: readonly PaletteItem[];
  readonly projects: readonly PaletteItem[];
  readonly settings: readonly PaletteItem[];
  readonly themes: readonly PaletteItem[];
  /* already for the current query, server order */
  readonly hits: readonly PaletteItem[];
  /* the open chat's folder; empty until asked */
  readonly files: readonly PaletteItem[];
  /* the open chat's bookmarks, newest first; empty until asked */
  readonly bookmarks: readonly PaletteItem[];
};

export const RECENT_CHATS = 8;
export const TYPED_LIMITS = { chats: 12, projects: 6, themes: 6 } as const;

export const ACTIONS_PREFIX = ">";

export function isActionsQuery(query: string): boolean {
  return query.trimStart().startsWith(ACTIONS_PREFIX);
}

function section(id: string, title: string, items: readonly PaletteItem[]): PaletteSection[] {
  return items.length === 0 ? [] : [{ id, title, items }];
}

function recentChats(chats: readonly PaletteItem[], context: RankContext): PaletteItem[] {
  const score = (item: PaletteItem): number =>
    frecencyScore(context.frecency.get(item.key), context.now);

  return chats
    .toSorted((one, two) => score(two) - score(one) || (two.recency ?? 0) - (one.recency ?? 0))
    .slice(0, RECENT_CHATS);
}

function rootSections(
  query: string,
  sources: PaletteSources,
  context: RankContext,
): PaletteSection[] {
  if (isActionsQuery(query)) {
    const rest = query.trimStart().slice(ACTIONS_PREFIX.length);

    return section("actions", "Actions", rankItems(sources.actions, rest, context));
  }

  if (query.trim() === "") {
    return [
      ...section("actions", "Actions", sources.actions),
      ...section("recent", "Recent chats", recentChats(sources.chats, context)),
    ];
  }

  return [
    ...section("chats", "Chats", rankItems(sources.chats, query, context, TYPED_LIMITS.chats)),
    ...section(
      "projects",
      "Projects",
      rankItems(sources.projects, query, context, TYPED_LIMITS.projects),
    ),
    ...section("actions", "Actions", rankItems(sources.actions, query, context)),
    ...section("settings", "Settings", [
      ...rankItems(sources.settings, query, context),
      ...rankItems(sources.themes, query, context, TYPED_LIMITS.themes),
    ]),
    /* last, so arriving hits never move rows above */
    ...section("hits", "In messages", sources.hits),
  ];
}

export function paletteSections(
  menu: PaletteMenu,
  query: string,
  sources: PaletteSources,
  context: RankContext,
): PaletteSection[] {
  if (menu === "files") {
    const files =
      query.trim() === ""
        ? recentFiles(sources.files, context.frecency, context.now)
        : rankItems(sources.files, query, context, FILE_LIMIT);

    return section("files", "Files", files);
  }

  if (menu === "bookmarks") {
    const marks =
      query.trim() === "" ? sources.bookmarks : rankItems(sources.bookmarks, query, context);

    return section("bookmarks", "Bookmarks", marks);
  }

  if (menu === "theme") {
    return section("themes", "Themes", rankItems(sources.themes, query, context));
  }

  if (menu === "new-chat-in") {
    return section("projects", "New chat in", rankItems(sources.projects, query, context));
  }

  return rootSections(query, sources, context);
}

export function flatItems(sections: readonly PaletteSection[]): PaletteItem[] {
  return sections.flatMap((each) => each.items);
}

/* message search runs only for plain root queries */
export function messageQuery(menu: PaletteMenu, query: string): string {
  return menu === "root" && !isActionsQuery(query) ? query.trim() : "";
}

export function highlightQuery(query: string): string {
  return isActionsQuery(query) ? query.trimStart().slice(ACTIONS_PREFIX.length) : query;
}

export type SectionsFor = (
  menu: PaletteMenu,
  query: string,
  sources: PaletteSources,
  context: RankContext,
) => PaletteSection[];

/* selection is not an input; never reranks */
export function rememberSections(): SectionsFor {
  let last: { args: Parameters<SectionsFor>; sections: PaletteSection[] } | null = null;

  return (...args) => {
    if (last && args.every((arg, at) => arg === last?.args[at])) {
      return last.sections;
    }

    last = { args, sections: paletteSections(...args) };
    return last.sections;
  };
}

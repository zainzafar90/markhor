import { useQuery } from "@tanstack/react-query";
import { useEffect, useMemo } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { useFolderFiles, type FilesLoad } from "../files/use-folder-files.ts";
import { projectScriptsQuery } from "../scripts/script-queries.ts";
import { scriptItems } from "../scripts/script-palette-items.ts";
import type { SearchState } from "../search/search-client.ts";
import { useSearch } from "../search/use-search.ts";
import type { WorkspaceIndex } from "../shell/use-workspace-index.ts";
import { useNamedThemes } from "../theme/use-named-themes.ts";
import { useThemeState } from "../theme/use-theme-choice.ts";
import { actionItems, SETTING_ITEMS, type ActionState } from "./palette-actions.ts";
import type { PaletteMenu } from "./palette-item.ts";
import { messageQuery, type PaletteSources } from "./palette-model.ts";
import type { NoteRetry, ProjectsLoad } from "./palette-note.ts";
import { chatItems, hitItems, projectItems, themeItems } from "./palette-sources.ts";
import { useChatBookmarks, type BookmarksLoad } from "../timeline/use-chat-bookmarks.ts";
import { usePaletteProjects } from "./use-palette-projects.ts";

export type PaletteData = {
  sources: PaletteSources;
  messages: SearchState;
  projects: ProjectsLoad;
  files: FilesLoad;
  bookmarks: BookmarksLoad;
  retry(what: NoteRetry): void;
};

/* local items need no network; messages are debounced */
export function usePaletteSources(
  index: WorkspaceIndex,
  actions: ActionState,
  menu: PaletteMenu,
  query: string,
): PaletteData {
  const session = useAppSession();
  const search = useSearch();
  const theme = useThemeState();
  const palette = usePaletteProjects();
  const envs = useMemo(
    () =>
      index.envs.map((env) => ({ ...env, projects: palette.byEnv.get(env.key) ?? env.projects })),
    [index.envs, palette.byEnv],
  );
  const chats = useMemo(
    () => chatItems(envs, (envKey, id) => index.worktree(envKey, id)?.branch ?? null),
    [envs, index],
  );
  const projects = useMemo(() => projectItems(envs), [envs]);
  const named = useNamedThemes();
  const themes = useMemo(() => themeItems([...named, ...theme.custom]), [named, theme.custom]);
  const chatId = actions.chat?.conversationId ?? null;
  const projectId = actions.chat?.projectId ?? null;
  const folder = useFolderFiles(chatId, menu === "files");
  const marks = useChatBookmarks(chatId, menu === "bookmarks");
  const scripts = useQuery({
    ...projectScriptsQuery(session, projectId),
    enabled: projectId !== null,
  });
  const scriptRows = scripts.data;
  const actionRows = useMemo(
    () => [
      ...actionItems(actions),
      ...(actions.chat ? scriptItems(scriptRows ?? [], actions.chat) : []),
    ],
    [actions, scriptRows],
  );
  const text = messageQuery(menu, query);
  const { update } = search;

  useEffect(() => update(text), [update, text]);

  const hits = useMemo(
    () =>
      search.state.kind === "results" && search.state.query === text
        ? hitItems(
            search.state.hits,
            session.environment.key,
            (id) => index.chat(id)?.summary.title ?? null,
          )
        : [],
    [search.state, text, session.environment.key, index],
  );
  const sources = useMemo(
    () => ({
      actions: actionRows,
      chats,
      projects,
      settings: SETTING_ITEMS,
      themes,
      hits,
      files: folder.items,
      bookmarks: marks.items,
    }),
    [actionRows, chats, projects, themes, hits, folder.items, marks.items],
  );

  return {
    sources,
    messages: search.state,
    projects: palette.load,
    files: folder.load,
    bookmarks: marks.load,
    retry: (what) => {
      if (what === "bookmarks") {
        marks.retry();
      } else if (what === "files") {
        folder.retry();
      } else if (what === "messages") {
        search.retry();
      } else {
        palette.retry();
      }
    },
  };
}

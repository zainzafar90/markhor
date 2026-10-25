import { useEffect, useMemo } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { SearchState } from "../search/search-client.ts";
import { useSearch } from "../search/use-search.ts";
import type { WorkspaceIndex } from "../shell/use-workspace-index.ts";
import { namedThemes } from "../theme/theme-named.ts";
import { useThemeState } from "../theme/use-theme-choice.ts";
import { actionItems, SETTING_ITEMS, type ActionState } from "./palette-actions.ts";
import type { PaletteMenu } from "./palette-item.ts";
import { messageQuery, type PaletteSources } from "./palette-model.ts";
import { chatItems, hitItems, projectItems, themeItems } from "./palette-sources.ts";

export type PaletteData = { sources: PaletteSources; messages: SearchState; retry(): void };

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
  const { envs } = index;
  const chats = useMemo(
    () => chatItems(envs, (envKey, id) => index.worktree(envKey, id)?.branch ?? null),
    [envs, index],
  );
  const projects = useMemo(() => projectItems(envs), [envs]);
  const themes = useMemo(() => themeItems([...namedThemes(), ...theme.custom]), [theme.custom]);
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

  return {
    sources: {
      actions: actionItems(actions),
      chats,
      projects,
      settings: SETTING_ITEMS,
      themes,
      hits,
    },
    messages: search.state,
    retry: search.retry,
  };
}

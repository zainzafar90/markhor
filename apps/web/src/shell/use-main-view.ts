import { useCallback, useMemo, useSyncExternalStore } from "react";

import type { ConversationMode } from "../contract/conversation/conversation-contract.ts";
import type { CreationState } from "../conversations/use-conversation-creator.ts";
import { parseSection, type SettingsSectionId } from "../settings/page/settings-sections.ts";

export type MainView =
  | { kind: "chat" }
  | { kind: "worktrees"; envKey: string; projectId: string | null }
  | { kind: "usage"; envKey: string }
  | { kind: "schedule"; envKey: string }
  | { kind: "compare"; envKey: string; groupId: string }
  | { kind: "prs"; envKey: string; projectId: string }
  | { kind: "archived" }
  | { kind: "away" }
  | {
      kind: "settings";
      section: SettingsSectionId | null;
      envKey: string | null;
      projectId: string | null;
    };

const ENV_VIEWS = ["usage", "schedule"] as const;

export const VIEW_PARAMS = ["view", "env", "project", "group", "section"] as const;

export function settingsView(
  section: SettingsSectionId | null,
  scope: { envKey?: string | null; projectId?: string | null } = {},
): MainView {
  return {
    kind: "settings",
    section,
    envKey: scope.envKey ?? null,
    projectId: scope.projectId ?? null,
  };
}

/* mode null: the server applies the project's saved default */
export function changeBaseView(
  creation: CreationState,
  savedStart: ConversationMode | null,
): MainView | null {
  const worktree = (creation.mode ?? savedStart) === "worktree";

  if (creation.kind !== "failed" || !worktree || creation.projectId === null) {
    return null;
  }

  return settingsView("worktrees", { envKey: creation.envKey, projectId: creation.projectId });
}

function orNull(value: string): string | null {
  return value === "" ? null : value;
}

/* links saved before settings had sections still land */
function legacySettings(view: string, env: string): MainView | null {
  if (view === "connections") {
    return settingsView("servers");
  }

  return view === "agents" ? settingsView("agents", { envKey: orNull(env) }) : null;
}

function subscribe(listener: () => void): () => void {
  window.addEventListener("popstate", listener);
  return () => window.removeEventListener("popstate", listener);
}

/* the joined params keep the snapshot a string */
function readParams(): string {
  const params = new URLSearchParams(window.location.search);

  return VIEW_PARAMS.map((key) => params.get(key) ?? "").join("\n");
}

export function parseMainView(joined: string): MainView {
  const [view = "", env = "", project = "", group = "", section = ""] = joined.split("\n");

  if (view === "worktrees" && env !== "") {
    return { kind: "worktrees", envKey: env, projectId: orNull(project) };
  }

  if (view === "prs" && env !== "" && project !== "") {
    return { kind: "prs", envKey: env, projectId: project };
  }

  const envView = ENV_VIEWS.find((kind) => kind === view);

  if (envView !== undefined && env !== "") {
    return { kind: envView, envKey: env };
  }

  if (view === "compare" && env !== "" && group !== "") {
    return { kind: "compare", envKey: env, groupId: group };
  }

  if (view === "settings") {
    return settingsView(parseSection(section), {
      envKey: orNull(env),
      projectId: orNull(project),
    });
  }

  const legacy = legacySettings(view, env);

  if (legacy !== null) {
    return legacy;
  }

  if (view === "away") {
    return { kind: "away" };
  }

  return view === "archived" ? { kind: "archived" } : { kind: "chat" };
}

function viewParams(next: MainView): URLSearchParams {
  const params = new URLSearchParams(window.location.search);

  VIEW_PARAMS.forEach((key) => params.delete(key));

  if (next.kind !== "chat") {
    params.set("view", next.kind);
  }

  if ("envKey" in next && next.envKey !== null) {
    params.set("env", next.envKey);
  }

  if (next.kind === "settings" && next.section !== null) {
    params.set("section", next.section);
  }

  if (next.kind === "compare") {
    params.set("group", next.groupId);
  }

  if (
    (next.kind === "prs" || next.kind === "worktrees" || next.kind === "settings") &&
    next.projectId !== null
  ) {
    params.set("project", next.projectId);
  }

  return params;
}

/* shareable view state lives in the URL */
export function useMainView(): [MainView, (view: MainView) => void] {
  const joined = useSyncExternalStore(subscribe, readParams);
  const view = useMemo(() => parseMainView(joined), [joined]);

  const show = useCallback((next: MainView) => {
    window.history.pushState(null, "", `${window.location.pathname}?${viewParams(next)}`);
    window.dispatchEvent(new PopStateEvent("popstate"));
  }, []);

  return [view, show];
}

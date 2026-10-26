import { useCallback, useMemo, useSyncExternalStore } from "react";

export type MainView =
  | { kind: "chat" }
  | { kind: "worktrees"; envKey: string; projectId: string | null }
  | { kind: "usage"; envKey: string }
  | { kind: "schedule"; envKey: string }
  | { kind: "agents"; envKey: string }
  | { kind: "compare"; envKey: string; groupId: string }
  | { kind: "prs"; envKey: string; projectId: string }
  | { kind: "archived" };

export const VIEW_PARAMS = ["view", "env", "project", "group"] as const;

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
  const [view = "", env = "", project = "", group = ""] = joined.split("\n");

  if (view === "worktrees" && env !== "") {
    return { kind: "worktrees", envKey: env, projectId: project === "" ? null : project };
  }

  if (view === "prs" && env !== "" && project !== "") {
    return { kind: "prs", envKey: env, projectId: project };
  }

  if (view === "usage" && env !== "") {
    return { kind: "usage", envKey: env };
  }

  if (view === "schedule" && env !== "") {
    return { kind: "schedule", envKey: env };
  }

  if (view === "agents" && env !== "") {
    return { kind: "agents", envKey: env };
  }

  if (view === "compare" && env !== "" && group !== "") {
    return { kind: "compare", envKey: env, groupId: group };
  }

  return view === "archived" ? { kind: "archived" } : { kind: "chat" };
}

/* shareable view state lives in the URL */
export function useMainView(): [MainView, (view: MainView) => void] {
  const joined = useSyncExternalStore(subscribe, readParams);
  const view = useMemo(() => parseMainView(joined), [joined]);

  const show = useCallback((next: MainView) => {
    const params = new URLSearchParams(window.location.search);

    VIEW_PARAMS.forEach((key) => params.delete(key));

    if (next.kind !== "chat") {
      params.set("view", next.kind);
    }

    if (
      next.kind === "worktrees" ||
      next.kind === "usage" ||
      next.kind === "schedule" ||
      next.kind === "agents" ||
      next.kind === "compare" ||
      next.kind === "prs"
    ) {
      params.set("env", next.envKey);
    }

    if (next.kind === "prs") {
      params.set("project", next.projectId);
    }

    if (next.kind === "compare") {
      params.set("group", next.groupId);
    }

    if (next.kind === "worktrees" && next.projectId !== null) {
      params.set("project", next.projectId);
    }

    window.history.pushState(null, "", `${window.location.pathname}?${params}`);
    window.dispatchEvent(new PopStateEvent("popstate"));
  }, []);

  return [view, show];
}

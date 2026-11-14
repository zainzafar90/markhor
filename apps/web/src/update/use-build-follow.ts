import { useQueryClient, type QueryClient } from "@tanstack/react-query";
import { useEffect, useState } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import { conversationsKey } from "../environments/env-query-keys.ts";
import { buildAction, hasTypedDraft, parseBuild } from "./update-build.ts";

/* what this page was loaded with */
function loadedBuild(): string | null {
  return document.querySelector('meta[name="markhor-build"]')?.getAttribute("content") ?? null;
}

async function servedBuild(): Promise<string | null> {
  try {
    const response = await fetch("/", { cache: "no-store" });

    return response.ok ? parseBuild(await response.text()) : null;
  } catch {
    return null;
  }
}

function anyRunning(client: QueryClient, sessions: readonly AppSession[]): boolean {
  return sessions.some((session) =>
    client
      .getQueryData<ConversationSummary[]>(conversationsKey(session.environment.key))
      ?.some((chat) => chat.status === "running" || chat.status === "queued"),
  );
}

function typing(): boolean {
  try {
    return hasTypedDraft(localStorage);
  } catch {
    return true;
  }
}

/* on reconnect and focus; true: offer Reload */
export function useBuildFollow(sessions: readonly AppSession[]): boolean {
  const client = useQueryClient();
  const [stale, setStale] = useState(false);

  useEffect(() => {
    async function check(): Promise<void> {
      const action = buildAction({
        loaded: loadedBuild(),
        served: await servedBuild(),
        typing: typing(),
        running: anyRunning(client, sessions),
      });

      if (action === "reload") {
        window.location.reload();
      }

      setStale(action === "notice");
    }

    const stops = sessions.map((session) => {
      let last = session.sync.snapshot().connection;

      return session.sync.subscribe(() => {
        const next = session.sync.snapshot().connection;

        if (next === "connected" && last !== "connected") {
          void check();
        }

        last = next;
      });
    });
    const onFocus = (): void => void check();

    window.addEventListener("focus", onFocus);
    /* a lazy chunk the server no longer has */
    window.addEventListener("vite:preloadError", onFocus);

    return () => {
      stops.forEach((stop) => stop());
      window.removeEventListener("focus", onFocus);
      window.removeEventListener("vite:preloadError", onFocus);
    };
  }, [client, sessions]);

  return stale;
}

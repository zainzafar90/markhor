import { useQuery } from "@tanstack/react-query";
import { useEffect } from "react";

import type { AppSession } from "../../app/app-session.ts";
import { findAction } from "../../shortcuts/shortcut-match.ts";
import { isRecordingTarget } from "../../shortcuts/shortcut-record.ts";
import { scriptNameOf } from "./shortcut-script-action.ts";
import { useShortcutBindings } from "../../shortcuts/use-shortcut-bindings.ts";
import { useLatest } from "../../ui/use-latest.ts";
import { projectScriptsQuery } from "../script-queries.ts";
import { useOwnedScriptLauncher } from "../use-script-launcher.ts";

/* only this chat project scripts */
export function useScriptHotkeys(
  session: AppSession,
  conversationId: string,
  projectId: string | null,
): void {
  const { bindings } = useShortcutBindings();
  const launch = useOwnedScriptLauncher();
  const scripts = useQuery({
    ...projectScriptsQuery(session, projectId),
    enabled: projectId !== null,
  });
  const names = useLatest(scripts.data?.map((script) => script.name) ?? []);
  const run = useLatest((name: string) => launch(session, conversationId, name));

  useEffect(() => {
    const listener = (event: KeyboardEvent): void => {
      if (event.defaultPrevented || event.repeat || isRecordingTarget(event.target)) {
        return;
      }

      const id = findAction(event, bindings);
      const name = id === null ? null : scriptNameOf(id);

      if (name === null || !names.current.includes(name)) {
        return;
      }

      event.preventDefault();
      run.current(name);
    };

    window.addEventListener("keydown", listener);

    return () => window.removeEventListener("keydown", listener);
  }, [bindings, names, run]);
}

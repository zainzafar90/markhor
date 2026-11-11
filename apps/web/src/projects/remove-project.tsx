import { useQueryClient } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { Project } from "../contract/workspace/project-contract.ts";
import { staleKeys } from "../environments/env-invalidation.ts";
import { workspaceErrorCopy } from "../errors/workspace-error-copy.ts";

type RemoveState = "idle" | "confirm" | "busy";

/* removes Markhor's record; the folder stays */
export function RemoveProject(props: {
  session: AppSession;
  project: Project;
  openChats: number;
  onRemoved(): void;
}): ReactElement {
  const queryClient = useQueryClient();
  const [state, setState] = useState<RemoveState>("idle");
  const [problem, setProblem] = useState<string | null>(null);
  const { session, openChats } = props;
  const blocked =
    openChats > 0
      ? `Archive its ${openChats} open ${openChats === 1 ? "chat" : "chats"} first.`
      : null;

  function remove(): void {
    setState("busy");
    void session.api.removeProject(props.project.project_id).then((result) => {
      setState("idle");

      if (result.kind !== "ok") {
        setProblem(workspaceErrorCopy(result, { envLabel: session.environment.label }));
        return;
      }

      staleKeys(session.environment.key, null).forEach(
        (queryKey) => void queryClient.invalidateQueries({ queryKey }),
      );
      props.onRemoved();
    });
  }

  return (
    <div className="remove-project">
      <button
        type="button"
        className="button quiet danger"
        data-confirm={state === "confirm" || undefined}
        aria-disabled={blocked !== null || state === "busy" || undefined}
        aria-describedby={blocked ? `remove-reason-${props.project.project_id}` : undefined}
        onClick={() => {
          if (blocked !== null || state === "busy") {
            return;
          }

          if (state === "confirm") {
            remove();
          } else {
            setState("confirm");
          }
        }}
      >
        {state === "confirm" ? "Remove · the folder stays" : "Remove project"}
      </button>
      {(blocked ?? problem) && (
        <span
          id={`remove-reason-${props.project.project_id}`}
          className="form-hint"
          role={problem ? "alert" : undefined}
        >
          {blocked ?? problem}
        </span>
      )}
    </div>
  );
}

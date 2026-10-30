import { useQuery } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import type { MarkhorApi } from "../../api/markhor-api.ts";
import type { AppSession } from "../../app/app-session.ts";
import type { SetProjectEnvCopy } from "../../contract/worktree-settings-contract.ts";
import { useWorktreeAction } from "../../worktrees/actions/use-worktree-action.ts";
import {
  envListProblem,
  parseEnvList,
} from "../../worktrees/settings/worktree-settings-draft.ts";
import { envCopyQuery } from "../../worktrees/worktree-queries.ts";
import { SettingsProblem, SettingsRow } from "../page/settings-row.tsx";

const save = (api: MarkhorApi, projectId: string, body: SetProjectEnvCopy) =>
  api.setEnvCopy(projectId, body);

const NOTE =
  "One path per line, relative to the project. A fresh worktree lacks untracked files, so these are copied in when it is made.";

function CopyEditor(props: {
  session: AppSession;
  projectId: string;
  paths: readonly string[];
  readOnly: boolean;
}): ReactElement {
  const [text, setText] = useState(props.paths.join("\n"));
  const [problem, setProblem] = useState<string | null>(null);
  const { state, run } = useWorktreeAction(props.session, save, undefined, {
    envCopy: props.projectId,
  });

  /* saves when you leave the box, and only if the list changed */
  function commit(): void {
    const paths = parseEnvList(text);
    const refused = envListProblem(paths);

    setProblem(refused);

    if (refused === null && paths.join("\n") !== props.paths.join("\n")) {
      run(props.projectId, { paths });
    }
  }

  return (
    <>
      <SettingsRow title="Files copied into new worktrees" note={NOTE} stacked>
        <textarea
          className="settings-area settings-paths"
          aria-label="Files copied into new worktrees"
          rows={4}
          value={text}
          spellCheck={false}
          placeholder=".env"
          disabled={props.readOnly}
          onChange={(event) => setText(event.target.value)}
          onBlur={commit}
        />
      </SettingsRow>
      {problem !== null && <SettingsProblem>{problem}</SettingsProblem>}
      {state.kind === "failed" && <SettingsProblem>{state.message}</SettingsProblem>}
    </>
  );
}

export function WorktreeCopyRow(props: {
  session: AppSession;
  projectId: string;
  readOnly: boolean;
}): ReactElement {
  const query = useQuery(envCopyQuery(props.session, props.projectId));

  if (query.isPending) {
    return <SettingsRow title="Files copied into new worktrees" note="Reading the list…" />;
  }

  if (query.isError) {
    return <SettingsProblem>{query.error.message}</SettingsProblem>;
  }

  return (
    <CopyEditor
      key={props.projectId}
      session={props.session}
      projectId={props.projectId}
      paths={query.data.paths}
      readOnly={props.readOnly}
    />
  );
}

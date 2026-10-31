import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import type { AppSession } from "../../app/app-session.ts";
import {
  envCopySaveKey,
  envCopySaves,
  sendEnvCopy,
  useSaveSlot,
} from "../../worktrees/settings/worktree-saves.ts";
import { envListProblem, parseEnvList } from "../../worktrees/settings/worktree-settings-draft.ts";
import { envCopyQuery } from "../../worktrees/worktree-queries.ts";
import { SettingsProblem, SettingsRow } from "../page/settings-row.tsx";

const NOTE =
  "One path per line, relative to the project. A fresh worktree lacks untracked files, so these are copied in when it is made.";

function CopyEditor(props: {
  session: AppSession;
  projectId: string;
  paths: readonly string[];
  readOnly: boolean;
}): ReactElement {
  const client = useQueryClient();
  const key = envCopySaveKey(props.session, props.projectId);
  const slot = useSaveSlot(envCopySaves, key);
  const saved = (slot.queued ?? slot.inflight)?.paths ?? props.paths;
  const [text, setText] = useState(saved.join("\n"));
  const [problem, setProblem] = useState<string | null>(null);

  /* saves when you leave the box, and only if the list changed */
  function commit(): void {
    const paths = parseEnvList(text);
    const refused = envListProblem(paths);

    setProblem(refused);

    if (refused === null && paths.join("\n") !== saved.join("\n")) {
      envCopySaves.save(key, { paths }, sendEnvCopy(props.session, client, props.projectId));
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
      {slot.error !== null && <SettingsProblem>{slot.error}</SettingsProblem>}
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

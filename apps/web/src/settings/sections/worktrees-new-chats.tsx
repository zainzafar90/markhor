import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import { failureMessage } from "../../api/markhor-api.ts";
import type { AppSession } from "../../app/app-session.ts";
import type { ConversationMode } from "../../contract/conversation/conversation-contract.ts";
import type { ProjectNewChats } from "../../contract/git/worktree-settings-contract.ts";
import { basesQuery, newChatsQuery } from "../../worktrees/worktree-queries.ts";
import { SettingsProblem, SettingsRow } from "../page/settings-row.tsx";
import { SettingsSelect } from "../page/settings-select.tsx";

const CURRENT = "";

const START_IN: readonly { value: ConversationMode; label: string }[] = [
  { value: "in_folder", label: "This folder" },
  { value: "worktree", label: "New worktree" },
];

function BaseRow(props: {
  session: AppSession;
  projectId: string;
  base: string | null;
  onChange(base: string | null): void;
}): ReactElement {
  const bases = useQuery(basesQuery(props.session, props.projectId));
  const names = bases.data?.bases.map((base) => base.name) ?? [];
  const saved = props.base !== null && !names.includes(props.base) ? [props.base] : [];

  return (
    <SettingsRow title="Branch from" note="New worktrees start from this branch.">
      <SettingsSelect
        label="Branch from"
        value={props.base ?? CURRENT}
        choices={[
          { value: CURRENT, label: "Current branch" },
          ...[...saved, ...names].map((name) => ({ value: name, label: name })),
        ]}
        onChange={(value) => props.onChange(value === CURRENT ? null : value)}
      />
    </SettingsRow>
  );
}

function Rows(props: {
  session: AppSession;
  projectId: string;
  chats: ProjectNewChats;
}): ReactElement {
  const client = useQueryClient();
  const { session, projectId, chats } = props;
  const [problem, setProblem] = useState<string | null>(null);

  async function save(start_in: ConversationMode, base: string | null): Promise<void> {
    const result = await session.api.setNewChats(projectId, { start_in, base });

    if (result.kind !== "ok") {
      setProblem(failureMessage(result, session.reportUnauthorized));
      return;
    }

    setProblem(null);
    client.setQueryData(newChatsQuery(session, projectId).queryKey, result.value);
  }

  return (
    <>
      <SettingsRow
        title="New chats start in"
        note="Used by New chat. The project menu still offers both."
      >
        <SettingsSelect
          label="New chats start in"
          value={chats.start_in}
          choices={START_IN}
          onChange={(value) => void save(value, chats.base)}
        />
      </SettingsRow>
      {chats.start_in === "worktree" && (
        <BaseRow
          session={session}
          projectId={projectId}
          base={chats.base}
          onChange={(base) => void save(chats.start_in, base)}
        />
      )}
      {problem !== null && <SettingsProblem>{problem}</SettingsProblem>}
    </>
  );
}

export function WorktreeNewChatsRows(props: {
  session: AppSession;
  projectId: string;
  readOnly: boolean;
}): ReactElement {
  const query = useQuery(newChatsQuery(props.session, props.projectId));

  if (query.isError) {
    return <SettingsRow title="New chats start in" note={query.error.message} />;
  }

  if (!query.data) {
    return <SettingsRow title="New chats start in" note="Reading…" />;
  }

  if (props.readOnly) {
    const place = query.data.start_in === "worktree" ? "A new worktree" : "This folder";

    return <SettingsRow title="New chats start in" note={place} />;
  }

  return <Rows key={props.projectId} {...props} chats={query.data} />;
}

import { useQuery } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import type { AppSession } from "../../app/app-session.ts";
import { projectsQuery } from "../../projects/use-projects.ts";
import { ScriptEditor } from "../../scripts/script-editor.tsx";
import { SettingsGroup, SettingsRow } from "../page/settings-row.tsx";
import { SettingsSelect } from "../page/settings-select.tsx";
import { pickProject } from "../page/settings-target.ts";
import { WorktreeCopyRow } from "./worktrees-copy-row.tsx";
import { WorktreeNewChatsRows } from "./worktrees-new-chats.tsx";
import "./worktrees-section.css";

/* per project: which files a new worktree gets, and what runs when it starts */
export function WorktreeProjectBlock(props: {
  session: AppSession;
  projectId: string | null;
  readOnly: boolean;
}): ReactElement {
  const [pages, setPages] = useState(1);
  const projects = useQuery(projectsQuery(props.session, "", pages));
  const [picked, setPicked] = useState<string | null>(null);
  const list = projects.data?.projects ?? [];
  const found = pickProject(list, projects.data?.more ?? false, picked ?? props.projectId);
  const searching = found.kind === "more" && !projects.isFetching;

  if (searching) {
    setPages(pages + 1);
  }

  if (found.kind === "more") {
    return (
      <SettingsGroup title="Per project">
        <SettingsRow title="Project" note="Looking for the project…" />
      </SettingsGroup>
    );
  }

  if (found.kind === "unavailable") {
    return (
      <SettingsGroup title="Per project">
        <SettingsRow title="Project" note="That project isn't available on this server." />
      </SettingsGroup>
    );
  }

  if (found.kind === "none") {
    return (
      <SettingsGroup title="Per project">
        <SettingsRow
          title="Projects"
          note="Add a project to choose which files its worktrees copy and what runs when one starts."
        />
      </SettingsGroup>
    );
  }

  const { project } = found;

  return (
    <SettingsGroup title="Per project">
      <SettingsRow title="Project" note="These apply to this project only.">
        <SettingsSelect
          label="Project"
          value={project.project_id}
          choices={list.map((each) => ({ value: each.project_id, label: each.name }))}
          onChange={setPicked}
        />
      </SettingsRow>
      <WorktreeNewChatsRows
        session={props.session}
        projectId={project.project_id}
        readOnly={props.readOnly}
      />
      <WorktreeCopyRow
        session={props.session}
        projectId={project.project_id}
        readOnly={props.readOnly}
      />
      <div className="settings-script">
        <ScriptEditor
          key={project.project_id}
          session={props.session}
          projectId={project.project_id}
        />
      </div>
    </SettingsGroup>
  );
}

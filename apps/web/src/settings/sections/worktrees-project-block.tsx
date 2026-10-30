import { useQuery } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import type { AppSession } from "../../app/app-session.ts";
import { projectsQuery } from "../../projects/use-projects.ts";
import { ScriptEditor } from "../../scripts/script-editor.tsx";
import { SettingsGroup, SettingsRow } from "../page/settings-row.tsx";
import { SettingsSelect } from "../page/settings-select.tsx";
import { WorktreeCopyRow } from "./worktrees-copy-row.tsx";
import "./worktrees-section.css";

/* per project: which files a new worktree gets, and what runs when it starts */
export function WorktreeProjectBlock(props: {
  session: AppSession;
  projectId: string | null;
  readOnly: boolean;
}): ReactElement {
  const projects = useQuery(projectsQuery(props.session, "", 1));
  const [picked, setPicked] = useState<string | null>(null);
  const list = projects.data?.projects ?? [];
  const wanted = picked ?? props.projectId;
  const project = list.find((each) => each.project_id === wanted) ?? list[0];

  if (project === undefined) {
    return (
      <SettingsGroup title="Per project">
        <SettingsRow
          title="Projects"
          note="Add a project to choose which files its worktrees copy and what runs when one starts."
        />
      </SettingsGroup>
    );
  }

  return (
    <SettingsGroup title="Per project">
      <SettingsRow title="Project" note="These two apply to this project only.">
        <SettingsSelect
          label="Project"
          value={project.project_id}
          choices={list.map((each) => ({ value: each.project_id, label: each.name }))}
          onChange={setPicked}
        />
      </SettingsRow>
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

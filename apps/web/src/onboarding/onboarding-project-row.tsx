import { useId, useState, type ReactElement } from "react";

import { DeckProjectIcon } from "../deck/deck-project-icon.tsx";
import { ExpandRow } from "./onboarding-row.tsx";
import { OnboardingAddFolder, type OnboardingProjectItem } from "./onboarding-project.tsx";

function Chosen(props: { projects: readonly OnboardingProjectItem[] }): ReactElement {
  const [first, ...rest] = props.projects;

  if (first === undefined) {
    return <span className="setup-action">Add a folder</span>;
  }

  return (
    <span className="setup-machine">
      <DeckProjectIcon projectId={first.projectId} name={first.name} />
      <span className="setup-machine-name" title={first.name}>
        {first.name}
      </span>
      {rest.length > 0 && <span className="setup-muted">+{rest.length}</span>}
    </span>
  );
}

export function OnboardingProjectRow(props: {
  projects: readonly OnboardingProjectItem[];
}): ReactElement {
  const id = useId();
  const [open, setOpen] = useState(false);

  return (
    <ExpandRow
      id={id}
      label="Project"
      summary={<Chosen projects={props.projects} />}
      open={open}
      onToggle={() => setOpen(!open)}
    >
      <OnboardingAddFolder onDone={() => setOpen(false)} />
    </ExpandRow>
  );
}

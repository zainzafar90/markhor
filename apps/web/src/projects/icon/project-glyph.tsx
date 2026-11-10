import type { ReactElement } from "react";

import { FolderIcon } from "../../art/icon.tsx";
import { useAppSession } from "../../app/app-context.tsx";
import { useProjectIconUrl } from "../../deck/card/deck-project-icon.tsx";
import { useProjectIconChoice } from "./use-project-icon-choices.ts";
import "./project-icon.css";

function FileGlyph(props: { projectId: string }): ReactElement {
  const url = useProjectIconUrl(props.projectId);

  return url === null ? (
    <FolderIcon size={15} />
  ) : (
    <span className="project-glyph" aria-hidden="true">
      <img src={url} alt="" />
    </span>
  );
}

/* chosen emoji or image, else folder */
export function ProjectGlyph(props: { envKey: string; projectId: string }): ReactElement {
  const session = useAppSession();
  const here = session.environment.key === props.envKey;
  const choice = useProjectIconChoice(here ? session : undefined, props.projectId);

  if (choice?.kind === "emoji") {
    return (
      <span className="project-glyph" aria-hidden="true">
        {choice.emoji}
      </span>
    );
  }

  return choice?.kind === "file" ? (
    <FileGlyph projectId={props.projectId} />
  ) : (
    <FolderIcon size={15} />
  );
}

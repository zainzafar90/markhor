import type { ReactElement } from "react";

import { FolderIcon } from "../../art/icon.tsx";
import type { AppSession } from "../../app/app-session.ts";
import { sessionFor, useEnvironments } from "../../environments/environments-context.tsx";
import { useProjectIconUrl } from "../../deck/card/deck-project-icon.tsx";
import { useProjectIconChoice } from "./use-project-icon-choices.ts";
import "./project-icon.css";

function FileGlyph(props: { projectId: string; session: AppSession }): ReactElement {
  const url = useProjectIconUrl(props.projectId, props.session);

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
  const session = sessionFor(useEnvironments(), props.envKey) ?? undefined;
  const choice = useProjectIconChoice(session, props.projectId);

  if (choice?.kind === "emoji") {
    return (
      <span className="project-glyph" aria-hidden="true">
        {choice.emoji}
      </span>
    );
  }

  return choice?.kind === "file" && session !== undefined ? (
    <FileGlyph projectId={props.projectId} session={session} />
  ) : (
    <FolderIcon size={15} />
  );
}

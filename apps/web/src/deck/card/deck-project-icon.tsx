import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { apiValue } from "../../api/api-value.ts";
import type { AppSession } from "../../app/app-session.ts";
import { useAppSession } from "../../app/app-context.tsx";
import { useImageSource } from "../../files/use-image-source.ts";
import { monogram, projectColor } from "./deck-project-colors.ts";

const ICON_FRESH_MS = 5 * 60_000;

/* null: no icon, or not loaded yet */
export function useProjectIconUrl(projectId: string | null, server?: AppSession): string | null {
  const own = useAppSession();
  const session = server ?? own;
  const query = useQuery({
    queryKey: ["project-icon", session.environment.key, projectId],
    queryFn: () => apiValue(session, session.api.readProjectIcon(projectId ?? "")),
    enabled: projectId !== null,
    staleTime: ICON_FRESH_MS,
    retry: false,
  });

  return useImageSource(query.data);
}

export function DeckProjectIcon(props: {
  projectId: string | null;
  name: string | null;
}): ReactElement {
  const color = projectColor(props.projectId);
  const url = useProjectIconUrl(props.projectId);

  if (url !== null) {
    return (
      <span className="deck-project-icon" aria-hidden="true">
        <img className="deck-project-icon-img" src={url} alt="" />
      </span>
    );
  }

  return (
    <span className="deck-project-icon" style={{ background: color }} aria-hidden="true">
      {monogram(props.name)}
    </span>
  );
}

import type { ReactElement } from "react";

import { monogram, projectColor } from "./deck-project-colors.ts";

/* ponytail: favicon lookup needs a project file route */
export function DeckProjectIcon(props: {
  projectId: string | null;
  name: string | null;
}): ReactElement {
  const color = projectColor(props.projectId);

  return (
    <span
      className="deck-project-icon"
      style={{ color, background: `color-mix(in srgb, ${color} 14%, transparent)` }}
      aria-hidden="true"
    >
      {monogram(props.name)}
    </span>
  );
}

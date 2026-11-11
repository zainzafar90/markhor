import type { ReactElement } from "react";

import type { IslandLimit } from "./usage-island-model.ts";

export function IslandBar(props: { percent: number; level: IslandLimit["level"] }): ReactElement {
  return (
    <span className="usage-meter" data-level={props.level} aria-hidden="true">
      <span className="usage-meter-fill" style={{ width: `${props.percent}%` }} />
    </span>
  );
}

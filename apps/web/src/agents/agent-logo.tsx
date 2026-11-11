import type { ReactElement } from "react";

import type { Harness } from "../contract/agent/harness-contract.ts";
import { markArt } from "../harness/harness-mark-paths.ts";

/* brand tile colours; others use the neutral tile */
const BRAND_TILE: Partial<Record<string, { background: string; color: string }>> = {
  claude: { background: "#d97757", color: "#ffffff" },
};

function tileKey(harness: Harness, acpAgent: string | null | undefined): string {
  return harness === "acp" ? (acpAgent ?? "acp") : harness;
}

/* flat 36px tile; initial when no real mark is known */
export function AgentLogo(props: {
  harness: Harness;
  acpAgent?: string | null;
  name: string;
}): ReactElement {
  const art = markArt(props.harness, props.acpAgent);
  const brand = BRAND_TILE[tileKey(props.harness, props.acpAgent)];

  if (art.kind === "glyph") {
    return (
      <span className="agent-logo agent-logo-initial" aria-hidden="true">
        {props.name.slice(0, 1).toUpperCase()}
      </span>
    );
  }

  const [x, y, width, height] = art.shape.viewBox;

  return (
    <span className="agent-logo" style={brand} aria-hidden="true">
      <svg viewBox={`${x} ${y} ${width} ${height}`} fill="currentColor">
        {art.shape.parts.map((part) => (
          <path
            key={part.d}
            d={part.d}
            fillOpacity={part.opacity}
            fillRule={part.evenOdd === true ? "evenodd" : undefined}
          />
        ))}
      </svg>
    </span>
  );
}

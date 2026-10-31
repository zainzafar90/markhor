import type { ReactElement } from "react";

import type { Harness } from "../contract/agent/harness-contract.ts";
import { HARNESS_LABEL } from "./harness-choice.ts";
import { markArt, type MarkArt } from "./harness-mark-paths.ts";

function MarkBody(props: { art: MarkArt }): ReactElement {
  const art = props.art;

  if (art.kind === "glyph") {
    return <path d={art.d} />;
  }

  return (
    <>
      {art.shape.parts.map((part) => (
        <path
          key={part.d}
          d={part.d}
          fill={art.color}
          fillOpacity={part.opacity}
          fillRule={part.evenOdd === true ? "evenodd" : undefined}
        />
      ))}
    </>
  );
}

function markFrame(art: MarkArt): { viewBox: string; stroke?: string } {
  if (art.kind === "glyph") {
    return { viewBox: "0 0 16 16", stroke: art.stroke };
  }

  return { viewBox: art.shape.viewBox.join(" ") };
}

export function HarnessMark(props: {
  harness: Harness | null;
  acpAgent?: string | null;
  label?: string;
  size?: number;
}): ReactElement | null {
  if (props.harness === null) {
    return null;
  }

  const size = props.size ?? 13;
  const label = props.label ?? HARNESS_LABEL[props.harness];
  const art = markArt(props.harness, props.acpAgent);
  const frame = markFrame(art);

  return (
    <svg
      className="harness-mark"
      width={size}
      height={size}
      viewBox={frame.viewBox}
      fill="none"
      stroke={frame.stroke}
      strokeWidth={1.7}
      strokeLinecap="round"
      strokeLinejoin="round"
      role={label === "" ? undefined : "img"}
      aria-label={label === "" ? undefined : label}
      aria-hidden={label === "" || undefined}
    >
      {label !== "" && <title>{label}</title>}
      <MarkBody art={art} />
    </svg>
  );
}

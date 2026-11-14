import type { ReactElement } from "react";

import { Icon } from "../../art/icon.tsx";
import { BrainIcon } from "../../art/kind-icons.tsx";
import { ToolKindIcon } from "../tool/tool-kind-icon.tsx";
import type { StepIcon } from "./step-summary.ts";

const SIZE = 16;

export function StepListIcon(): ReactElement {
  return (
    <Icon size={SIZE}>
      <path d="M10 6h10" />
      <path d="M10 12h10" />
      <path d="M10 18h10" />
      <path d="M4 6h.01" />
      <path d="M4 12h.01" />
      <path d="M4 18h.01" />
    </Icon>
  );
}

export function StepKindIcon(props: { icon: StepIcon }): ReactElement {
  switch (props.icon) {
    case "mixed": {
      return <StepListIcon />;
    }
    case "thought": {
      return <BrainIcon size={SIZE} />;
    }
    default: {
      return <ToolKindIcon kind={props.icon} />;
    }
  }
}

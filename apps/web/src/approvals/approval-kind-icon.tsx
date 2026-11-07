import type { ReactElement } from "react";

import {
  EyeIcon,
  GlobeIcon,
  PenIcon,
  PlanIcon,
  TerminalIcon,
  WrenchIcon,
} from "../art/kind-icons.tsx";
import type { ApprovalKind } from "./approval-kind.ts";

export function ApprovalKindIcon(props: { kind: ApprovalKind }): ReactElement {
  switch (props.kind) {
    case "command": {
      return <TerminalIcon size={14} />;
    }
    case "file_change": {
      return <PenIcon size={14} />;
    }
    case "file_read": {
      return <EyeIcon size={14} />;
    }
    case "web": {
      return <GlobeIcon size={14} />;
    }
    case "plan": {
      return <PlanIcon size={14} />;
    }
    case "other": {
      return <WrenchIcon size={14} />;
    }
  }
}

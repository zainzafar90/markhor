import type { ReactElement } from "react";

import { SearchIcon } from "../../art/icon.tsx";
import {
  BotIcon,
  EyeIcon,
  GlobeIcon,
  HammerIcon,
  PenIcon,
  PlanIcon,
  StopSquareIcon,
  TerminalIcon,
  WrenchIcon,
} from "../../art/kind-icons.tsx";
import type { ToolKind } from "../../contract/run/tool-facts-contract.ts";

const SIZE = 16;

export function ToolKindIcon(props: { kind: ToolKind; stops?: boolean }): ReactElement {
  if (props.stops === true) {
    return <StopSquareIcon size={SIZE} />;
  }

  switch (props.kind) {
    case "read": {
      return <EyeIcon size={SIZE} />;
    }
    case "edit": {
      return <PenIcon size={SIZE} />;
    }
    case "command": {
      return <TerminalIcon size={SIZE} />;
    }
    case "search": {
      return <SearchIcon size={SIZE} />;
    }
    case "web": {
      return <GlobeIcon size={SIZE} />;
    }
    case "mcp": {
      return <HammerIcon size={SIZE} />;
    }
    case "agent": {
      return <BotIcon size={SIZE} />;
    }
    case "todo":
    case "plan": {
      return <PlanIcon size={SIZE} />;
    }
    case "other": {
      return <WrenchIcon size={SIZE} />;
    }
  }
}

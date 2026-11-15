import type { ReactElement } from "react";

import type {
  CompactionCounts,
  CompactTrigger,
} from "../contract/conversation/context-contract.ts";
import { compactionText } from "./context-meter-model.ts";
import "../styles/context.css";

export function CompactionDivider(props: {
  counts: CompactionCounts;
  trigger?: CompactTrigger | undefined;
}): ReactElement {
  return <p className="compaction-divider">{compactionText(props.counts, props.trigger)}</p>;
}

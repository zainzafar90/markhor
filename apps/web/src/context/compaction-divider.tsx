import type { ReactElement } from "react";

import type { CompactionCounts } from "../contract/conversation/context-contract.ts";
import { compactionText } from "./context-meter-model.ts";
import "../styles/context.css";

export function CompactionDivider(props: { counts: CompactionCounts }): ReactElement {
  return <p className="compaction-divider">{compactionText(props.counts)}</p>;
}

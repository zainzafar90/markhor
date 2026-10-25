import type { ReactElement } from "react";

import { ContextBar } from "./context-bar.tsx";
import { formatTokens, meterText } from "./context-meter-model.ts";
import { useChatContext } from "./use-chat-context.ts";

/* composer footer; silent until the agent reports */
export function ContextIndicator(props: {
  conversationId: string;
  listed: boolean;
}): ReactElement | null {
  const { meter } = useChatContext(props.conversationId, props.listed);

  if (meter.kind === "unknown") {
    return null;
  }

  const short = meter.kind === "filled" ? `${meter.percent}%` : formatTokens(meter.used);
  const label = `Context ${meterText(meter)}`;

  return (
    <span className="context-indicator tabular" title={label} aria-label={label} role="img">
      <ContextBar meter={meter} />
      <span aria-hidden="true">{short}</span>
    </span>
  );
}

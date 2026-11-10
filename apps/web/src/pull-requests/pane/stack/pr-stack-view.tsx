import type { ReactElement } from "react";

import type { PrStack } from "../../../contract/git/stack/pull-request-stack-contract.ts";
import { stateText } from "../pr-format.ts";

/* renders nothing without a stack, so nothing shifts */
export function PrStackView(props: {
  stack: PrStack | null;
  current: number;
  onOpen(number: number): void;
}): ReactElement | null {
  if (props.stack === null) {
    return null;
  }

  return (
    <nav aria-label="Pull request stack" data-testid="pr-stack">
      <h3 className="label">Stack</h3>
      <ol className="pr-rows">
        {props.stack.items.map((item) => (
          <li key={item.number}>
            <button
              type="button"
              className="pr-row"
              aria-current={item.number === props.current ? "true" : undefined}
              onClick={() => props.onOpen(item.number)}
            >
              <span className="pr-row-title">
                {item.title} <span className="panel-muted">#{item.number}</span>
                {item.state === "draft" && <span className="pr-tag">{stateText(item.state)}</span>}
              </span>
            </button>
          </li>
        ))}
      </ol>
    </nav>
  );
}

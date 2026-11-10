import type { ReactElement } from "react";

import type { PrReactionCount } from "../../contract/git/pull-request-conversation-contract.ts";
import type {
  PrReaction,
  PrReactionSubject,
} from "../../contract/git/pull-request-write-contract.ts";
import { usePrScope } from "../pane/pr-scope.ts";
import { REACTION_PICKS, toggleWrite } from "./pr-reaction-model.ts";
import { usePrWriter } from "../write/pr-write-state.ts";
import "../../styles/pr-comment.css";

const GLYPHS = new Map(REACTION_PICKS.map((pick) => [pick.content, pick.glyph]));

export function PrReactionBar(props: {
  subject: PrReactionSubject;
  reactions: readonly PrReactionCount[];
}): ReactElement {
  const { subject, reactions } = props;
  const scope = usePrScope();
  const writer = usePrWriter();
  const locked = writer.state.kind === "sending" || !scope.online;

  function toggle(content: PrReaction): void {
    void writer.send(toggleWrite(subject, reactions, content), scope.head);
  }

  return (
    <div className="pr-reactions">
      {reactions.map((each) => (
        <button
          key={each.content}
          type="button"
          className="button small pr-reaction"
          aria-pressed={each.mine}
          aria-label={`${each.content.replace("_", " ")}, ${each.count}`}
          disabled={locked}
          onClick={() => toggle(each.content)}
        >
          <span aria-hidden="true">{GLYPHS.get(each.content)}</span> {each.count}
        </button>
      ))}
      <details className="pr-reaction-picker">
        <summary className="button small" aria-label="Add a reaction">
          React
        </summary>
        <div className="pr-reaction-picks">
          {REACTION_PICKS.map((pick) => (
            <button
              key={pick.content}
              type="button"
              className="button small"
              title={pick.label}
              aria-label={pick.label}
              disabled={locked}
              onClick={() => toggle(pick.content)}
            >
              {pick.glyph}
            </button>
          ))}
        </div>
      </details>
      <div className="pr-failure-slot">
        {writer.state.kind === "failed" && (
          <p className="pr-failure" role="alert">
            {writer.state.message}
          </p>
        )}
      </div>
    </div>
  );
}

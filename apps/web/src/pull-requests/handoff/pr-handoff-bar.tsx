import { useState, type ReactElement } from "react";

import { handoffOffers, signedOutNote, type HandoffOffer } from "./pr-handoff-model.ts";
import { stageHandoff, type StageResult } from "./pr-handoff-stage.ts";
import { usePrScope } from "../pane/pr-scope.ts";
import "../../styles/pr-handoff.css";

const STAGED = "Staged in the composer; nothing is sent. Read it, then press Send.";

/* only offers that apply; staging never sends */
export function PrHandoffBar(): ReactElement | null {
  const scope = usePrScope();
  const [result, setResult] = useState<StageResult | null>(null);
  const { conversationId } = scope;
  const offers = handoffOffers(scope.detail);

  if (conversationId === null || offers.length === 0) {
    return null;
  }

  const signedOut = signedOutNote(scope.detail, scope.envLabel);

  function stage(offer: HandoffOffer): void {
    if (conversationId !== null) {
      setResult(stageHandoff(conversationId, offer.kind, offer.build()));
    }
  }

  return (
    <section className="pr-handoff" aria-label="Hand off to the agent" data-testid="pr-handoff">
      <div className="pr-handoff-row">
        {offers.map((offer) => (
          <button
            key={offer.kind}
            type="button"
            className="button small"
            onClick={() => stage(offer)}
          >
            {offer.label}
          </button>
        ))}
      </div>
      {signedOut && (
        <p className="pr-handoff-note pr-failure" role="note">
          {signedOut}
        </p>
      )}
      {result?.kind === "staged" && (
        <p className="pr-handoff-note panel-muted" role="status">
          {STAGED}
        </p>
      )}
      {result?.kind === "failed" && (
        <p className="pr-handoff-note pr-failure" role="alert">
          {result.message}
        </p>
      )}
    </section>
  );
}

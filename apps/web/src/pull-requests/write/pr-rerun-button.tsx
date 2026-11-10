import type { ReactElement } from "react";

import type { PrChecks } from "../../contract/git/pull-request-checks-contract.ts";
import { rerunnableFailing } from "./pr-manage-model.ts";
import { usePrScope } from "../pane/pr-scope.ts";
import { usePrWriter } from "./pr-write-state.ts";
import "../../styles/pr-manage.css";

/* other CI systems keep only their Details link */
export function PrRerunButton(props: { checks: PrChecks }): ReactElement | null {
  const scope = usePrScope();
  const writer = usePrWriter();
  const count = rerunnableFailing(props.checks.checks);
  const sending = writer.state.kind === "sending";

  if (count === 0) {
    return null;
  }

  return (
    <div className="pr-rerun">
      <button
        type="button"
        className="button small"
        disabled={!scope.online || sending}
        title={scope.online ? undefined : `${scope.envLabel} is offline.`}
        onClick={() => void writer.send({ kind: "rerun" }, props.checks.head_sha)}
      >
        {sending ? "Re-running…" : "Re-run failed checks"}
      </button>
      <span className="panel-muted">Re-runs only the failed jobs of GitHub Actions runs.</span>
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

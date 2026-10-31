import type { ReactElement } from "react";

import { MAX_GROUP_TARGETS } from "../contract/chat-group-request-contract.ts";
import { lazyPane } from "../ui/lazy-pane.tsx";
import { useFanOutContext } from "./fan-out-context.tsx";
import { targetLabels } from "./fan-out-labels.ts";
import { runAtOnceText } from "./fan-out-spend.ts";
import { FanOutSpendLine } from "./fan-out-spend-line.tsx";
import { FanOutStatus } from "./fan-out-status.tsx";
import { FanOutTargetRow } from "./fan-out-target-row.tsx";
import type { FanOut } from "./use-fan-out.ts";
import "../styles/fan-out-composer.css";

const FanOutBaseField = lazyPane(
  () => import("./fan-out-base.tsx"),
  (module) => module.FanOutBaseField,
);

function Editor(props: { fanOut: FanOut }): ReactElement | null {
  const { fanOut } = props;
  const { first } = fanOut;
  const labels = targetLabels(fanOut.targets);

  if (first === null) {
    return null;
  }

  return (
    <section className="fan-out-strip" aria-label="Compare agents">
      <header className="fan-out-head">
        <h2 className="fan-out-heading">Compare</h2>
        <span className="fan-out-count">{runAtOnceText(fanOut.targets.length)}</span>
        <button type="button" className="fan-out-link fan-out-stop" onClick={fanOut.stop}>
          Use one model
        </button>
      </header>
      <ul className="fan-out-rows">
        <FanOutTargetRow
          label={`${labels[0]} (this chat)`}
          target={first.target}
          onHarness={null}
          onModel={first.chooseModel}
          onEffort={first.chooseEffort}
          onRemove={null}
        />
        {fanOut.others.map((target, index) => (
          <FanOutTargetRow
            key={index}
            label={labels[index + 1] ?? target.harness}
            target={target}
            onHarness={(harness) => fanOut.change(index, { harness, model: null, effort: null })}
            onModel={(model) =>
              fanOut.change(index, { model: model === "default" ? null : model, effort: null })
            }
            onEffort={(effort) =>
              fanOut.change(index, { effort: effort === "default" ? null : effort })
            }
            onRemove={() => fanOut.remove(index)}
          />
        ))}
      </ul>
      <button
        type="button"
        className="fan-out-link"
        disabled={fanOut.targets.length >= MAX_GROUP_TARGETS}
        onClick={fanOut.addPartner}
      >
        Add agent
      </button>
      {fanOut.check.kind === "blocked" && fanOut.check.because !== null && (
        <p className="fan-out-because">{fanOut.check.because}</p>
      )}
      {fanOut.check.kind === "ok" && fanOut.check.placement === "worktree" && (
        <FanOutBaseField base={fanOut.base} />
      )}
      <FanOutSpendLine
        targets={fanOut.targets}
        projectId={fanOut.projectId}
        placement={fanOut.check.kind === "ok" ? fanOut.check.placement : null}
      />
    </section>
  );
}

export function FanOutStrip(): ReactElement | null {
  const fanOut = useFanOutContext();

  if (fanOut === null) {
    return null;
  }

  return (
    <>
      {fanOut.on && <Editor fanOut={fanOut} />}
      <FanOutStatus send={fanOut.send} />
    </>
  );
}

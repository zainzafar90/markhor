import { Suspense, useState, type ReactElement } from "react";

import { CheckIcon, PlayIcon } from "./code-icons.tsx";
import { asksBeforeRun } from "./code-run-setting.ts";
import { deviceStorage } from "../../settings/device-storage.ts";
import type { RunCommand } from "./code-run.ts";
import { useFlash } from "../blocks/use-flash.ts";
import { lazyPane } from "../../ui/lazy-pane.tsx";

const CodeRunSheet = lazyPane(
  () => import("./code-run-sheet.tsx"),
  (module) => module.CodeRunSheet,
);

type Sheet = { kind: "closed" } | { kind: "open"; error: string | null };

export function CodeRunButton(props: { code: string; run: RunCommand }): ReactElement {
  const [sheet, setSheet] = useState<Sheet>({ kind: "closed" });
  const [sent, flashSent] = useFlash<true>();

  function onRun(): void {
    if (asksBeforeRun(deviceStorage())) {
      setSheet({ kind: "open", error: null });
      return;
    }

    const outcome = props.run(props.code);

    if (outcome.kind === "failed") {
      setSheet({ kind: "open", error: outcome.message });
      return;
    }

    flashSent(true);
  }

  return (
    <>
      <button
        type="button"
        className="md-code-action"
        aria-label={sent ? "Sent to the agent" : "Run this command"}
        onClick={onRun}
      >
        {sent ? <CheckIcon /> : <PlayIcon />}
        <span aria-hidden="true">{sent ? "Sent" : "Run"}</span>
      </button>
      {sheet.kind === "open" && (
        <Suspense fallback={null}>
          <CodeRunSheet
            code={props.code}
            run={props.run}
            error={sheet.error}
            onSent={() => {
              setSheet({ kind: "closed" });
              flashSent(true);
            }}
            onClose={() => setSheet({ kind: "closed" })}
          />
        </Suspense>
      )}
    </>
  );
}

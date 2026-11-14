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

export type CodeRunner = { sent: boolean; run(): void; sheet: ReactElement | null };

/* the sheet outlives a menu that started the run */
export function useCodeRun(code: string, run: RunCommand | null): CodeRunner {
  const [sheet, setSheet] = useState<Sheet>({ kind: "closed" });
  const [sent, flashSent] = useFlash<true>();

  function start(): void {
    if (run === null) {
      return;
    }

    if (asksBeforeRun(deviceStorage())) {
      setSheet({ kind: "open", error: null });
      return;
    }

    const outcome = run(code);

    if (outcome.kind === "failed") {
      setSheet({ kind: "open", error: outcome.message });
      return;
    }

    flashSent(true);
  }

  const shown =
    sheet.kind === "open" && run !== null ? (
      <Suspense fallback={null}>
        <CodeRunSheet
          code={code}
          run={run}
          error={sheet.error}
          onSent={() => {
            setSheet({ kind: "closed" });
            flashSent(true);
          }}
          onClose={() => setSheet({ kind: "closed" })}
        />
      </Suspense>
    ) : null;

  return { sent: sent !== null, run: start, sheet: shown };
}

export function CodeRunButton(props: { runner: CodeRunner }): ReactElement {
  const { sent, run } = props.runner;

  return (
    <button
      type="button"
      className="md-code-action"
      aria-label={sent ? "Sent to the agent" : "Run this command"}
      onClick={run}
    >
      {sent ? <CheckIcon /> : <PlayIcon />}
      <span aria-hidden="true">{sent ? "Sent" : "Run"}</span>
    </button>
  );
}

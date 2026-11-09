import { useState, type ReactElement } from "react";

import { resetAllShortcuts } from "./use-shortcut-bindings.ts";

type Step = { kind: "idle" } | { kind: "asking" } | { kind: "failed"; reason: string };

/* only the shortcut list; no other setting changes */
export function ShortcutResetAll(): ReactElement {
  const [step, setStep] = useState<Step>({ kind: "idle" });

  async function confirm(): Promise<void> {
    const result = await resetAllShortcuts();

    setStep(result.ok ? { kind: "idle" } : { kind: "failed", reason: result.reason });
  }

  if (step.kind === "asking") {
    return (
      <div className="shortcut-reset-all" role="alertdialog" aria-label="Reset all shortcuts">
        <span>Put every shortcut back to its default? Other settings stay as they are.</span>
        <button type="button" className="button danger" onClick={() => void confirm()}>
          Reset all
        </button>
        <button type="button" className="button" onClick={() => setStep({ kind: "idle" })}>
          Keep mine
        </button>
      </div>
    );
  }

  return (
    <div className="shortcut-reset-all">
      <button type="button" className="button" onClick={() => setStep({ kind: "asking" })}>
        Reset all shortcuts
      </button>
      {step.kind === "failed" && (
        <p className="form-error" role="alert">
          {step.reason}
        </p>
      )}
    </div>
  );
}

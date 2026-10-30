import { useState, type ReactElement } from "react";

import { copyText } from "../ui/browser-copy.ts";
import { OnboardingDisclosure } from "./onboarding-disclosure.tsx";

/* a command to copy behind a disclosure; Markhor never runs it */
export function OnboardingCommand(props: { command: string; label?: string }): ReactElement {
  const [note, setNote] = useState<string | null>(null);

  async function copy(): Promise<void> {
    const result = await copyText(props.command);

    if (result.kind === "failed") {
      setNote(result.message);
      return;
    }

    setNote(result.kind === "copied" ? "Copied" : "Selected; copy it");
  }

  return (
    <div className="onboarding-command">
      {props.label && <p className="onboarding-command-label">{props.label}</p>}
      <OnboardingDisclosure label="Show command">
        <div className="onboarding-command-line">
          <code>{props.command}</code>
          <button
            type="button"
            className="button small"
            aria-label={`Copy ${props.command}`}
            onClick={() => void copy()}
          >
            Copy
          </button>
        </div>
        <p className="onboarding-command-note" role="status">
          {note ?? ""}
        </p>
      </OnboardingDisclosure>
    </div>
  );
}

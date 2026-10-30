import { useId, useState, type ReactElement } from "react";

import { deviceStorage } from "../settings/device-storage.ts";
import { createPushApi } from "./push-api.ts";
import { turnPushOff, turnPushOn } from "./push-device.ts";
import { DELIVERY_UNCERTAIN, type PushOutcome } from "./push-outcome.ts";
import { readPushState, readPushRecord } from "./push-record.ts";
import { browserPushSupport, type PushSupport } from "./push-support.ts";

type ToggleState = { on: boolean; busy: boolean; problem: string | null };

const SUPPORT_NOTE: Record<Exclude<PushSupport, "ready">, string> = {
  "install-first":
    "On iPhone and iPad, add Markhor to your Home Screen (Share, then Add to Home Screen) and open it from there first.",
  "needs-https": "Needs the HTTPS address of this server.",
  unsupported: "This browser can't receive push notifications.",
};

const READY_NOTE =
  "Pushes to this device when a run finishes, fails or needs you, even when locked.";

function problemOf(outcome: PushOutcome): string | null {
  if (outcome.kind === "blocked") {
    return "Blocked in this browser's notification settings.";
  }

  return outcome.kind === "failed" || outcome.kind === "unknown" ? outcome.message : null;
}

/* quiet: the ready note shows only when something is wrong */
export function PushToggle(props: { quiet?: boolean }): ReactElement {
  const id = useId();
  const [support] = useState(browserPushSupport);
  const [state, setState] = useState<ToggleState>(() => {
    const stored = readPushState(deviceStorage());

    return {
      on: stored !== "off",
      busy: false,
      problem: stored === "unknown" ? DELIVERY_UNCERTAIN : null,
    };
  });

  async function change(on: boolean): Promise<void> {
    const api = createPushApi();
    const record = readPushRecord(deviceStorage());

    setState({ ...state, busy: true, problem: null });

    const outcome = on ? await turnPushOn(api, true) : await turnPushOff(api, record);
    const subscriptionId = outcome.kind === "on" ? outcome.subscriptionId : null;
    const stillOn = outcome.kind === "unknown" || (outcome.kind === "failed" && !on);

    setState({ on: subscriptionId !== null || stillOn, busy: false, problem: problemOf(outcome) });
  }

  const note = support === "ready" ? READY_NOTE : SUPPORT_NOTE[support];
  const hidden = props.quiet === true && support === "ready" && state.problem === null;

  return (
    <div className="notify-setting">
      <label htmlFor={id}>
        <input
          id={id}
          type="checkbox"
          checked={state.on}
          disabled={support !== "ready" || state.busy}
          aria-describedby={hidden ? undefined : `${id}-note`}
          onChange={(event) => void change(event.target.checked)}
        />
        Phone notifications
      </label>
      {!hidden && (
        <p id={`${id}-note`} className="sidebar-note">
          {state.problem ?? note}
        </p>
      )}
    </div>
  );
}

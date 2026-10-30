import type { ReactElement } from "react";

import { NotifyToggle } from "../notifications/notify-toggle.tsx";
import { PushToggle } from "../push/push-toggle.tsx";
import type { FlowKind } from "./onboarding-steps.ts";

/* the phone gets push with its Home Screen hint; desktop gets browser alerts */
export function OnboardingNotify(props: { kind: FlowKind }): ReactElement {
  return (
    <div className="onboarding-toggle">
      {props.kind === "phone" ? <PushToggle /> : <NotifyToggle quiet />}
    </div>
  );
}

import type { ReactElement } from "react";

import { hasNativeNotices } from "../notifications/notify-native.ts";
import { NotifyToggle } from "../notifications/notify-toggle.tsx";
import { PushToggle } from "../push/push-toggle.tsx";
import { NOTIFY_LINE_NATIVE } from "./onboarding-copy.ts";
import { SetupRow } from "./onboarding-row.tsx";
import type { FlowKind } from "./use-onboarding-device.ts";

/* the phone gets push with its Home Screen hint; desktop gets browser alerts */
export function OnboardingNotifyRow(props: { kind: FlowKind }): ReactElement {
  const native = hasNativeNotices();

  return (
    <SetupRow label="Notifications" note={native ? NOTIFY_LINE_NATIVE : null}>
      <span className="setup-toggle">
        {props.kind === "phone" ? <PushToggle quiet /> : <NotifyToggle quiet />}
      </span>
    </SetupRow>
  );
}

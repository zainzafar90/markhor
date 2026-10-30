import type { ReactElement } from "react";

import { HarnessMark } from "../harness/harness-mark.tsx";
import { StatusRing } from "../status/status-ring.tsx";
import { ACP_STATUS, type AcpEntry } from "./onboarding-acp-model.ts";

/* the server lists it; whether it is signed in is not known */
export function OnboardingAcpRow(props: { entry: AcpEntry }): ReactElement {
  const { entry } = props;

  return (
    <li className="onboarding-row onboarding-agent" data-status="configured">
      <span className="onboarding-row-name">
        <HarnessMark harness="acp" acpAgent={entry.id} label={entry.label} size={14} />
        {entry.label}
      </span>
      <span className="onboarding-row-status">
        <StatusRing status="queued" decorative />
        {ACP_STATUS}
      </span>
    </li>
  );
}

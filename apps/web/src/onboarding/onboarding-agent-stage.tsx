import { useMemo, type ReactElement } from "react";

import { OnboardingField } from "./field/onboarding-field.tsx";
import { AgentDockFigure } from "./objects/agent-dock-figure.tsx";
import type { MachineScan } from "./onboarding-agents-model.ts";
import { dockSockets } from "./onboarding-object-state.ts";

/* the dock on a faint field; one socket per known agent */
export function OnboardingAgentStage(props: { scan: MachineScan }): ReactElement {
  const sockets = useMemo(() => dockSockets(props.scan), [props.scan]);

  return (
    <div className="onboarding-stage">
      <OnboardingField variant="dock" />
      <AgentDockFigure sockets={sockets} />
    </div>
  );
}

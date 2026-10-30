import type { ReactElement } from "react";

import { WelcomeArt } from "./art/welcome-art.tsx";
import { WELCOME_ACCENT, WELCOME_TITLE } from "./onboarding-copy.ts";
import { TitleText } from "./onboarding-title-text.tsx";

/* the art and the headline; nothing here is interactive */
export function OnboardingStage(): ReactElement {
  return (
    <div className="setup-stage">
      <WelcomeArt />
      <h1 id="onboarding-title" className="setup-title" tabIndex={-1}>
        <TitleText title={WELCOME_TITLE} accent={WELCOME_ACCENT} />
      </h1>
    </div>
  );
}

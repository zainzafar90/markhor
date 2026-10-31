import type { ReactElement } from "react";

import { HornMark } from "./art/horn-mark.tsx";
import { OnboardingAgentsRow } from "./onboarding-agents-row.tsx";
import { WELCOME_LINE, WELCOME_TITLE } from "./onboarding-copy.ts";
import { OnboardingLookRow } from "./onboarding-look-row.tsx";
import { OnboardingMachineRow } from "./onboarding-machine-row.tsx";
import type { MachineInfo } from "./onboarding-machines-model.ts";
import { OnboardingNotifyRow } from "./onboarding-notify-row.tsx";
import { OnboardingProjectRow } from "./onboarding-project-row.tsx";
import type { OnboardingProjectItem } from "./onboarding-project.tsx";
import type { FlowKind } from "./use-onboarding-device.ts";
import type { OnboardingScan } from "./use-onboarding-scan.ts";

export type ColumnProps = {
  kind: FlowKind;
  canNotify: boolean;
  infos: readonly MachineInfo[];
  scan: OnboardingScan;
  chatIds: ReadonlyMap<string, string>;
  projects: readonly OnboardingProjectItem[];
  onShowTerminal(chatId: string): void;
  onStart(): void;
};

export function OnboardingColumn(props: ColumnProps): ReactElement {
  return (
    <div className="setup-column">
      <header className="setup-head">
        <p className="setup-brand">
          <HornMark />
          Markhor
        </p>
        <h1 id="onboarding-title" className="setup-title" tabIndex={-1}>
          {WELCOME_TITLE}
        </h1>
        <p className="setup-line">{WELCOME_LINE}</p>
      </header>
      <div className="setup-scroll">
        <ul className="setup-rows" aria-label="Setup">
          <OnboardingLookRow />
          {props.kind === "desktop" && <OnboardingMachineRow infos={props.infos} />}
          {props.kind === "desktop" && (
            <OnboardingAgentsRow
              scan={props.scan}
              chatIds={props.chatIds}
              onShowTerminal={props.onShowTerminal}
            />
          )}
          {props.kind === "desktop" && <OnboardingProjectRow projects={props.projects} />}
          {props.canNotify && <OnboardingNotifyRow kind={props.kind} />}
        </ul>
      </div>
      <div className="setup-foot">
        <button type="button" className="button primary setup-start" onClick={props.onStart}>
          Start
        </button>
      </div>
    </div>
  );
}

import { useMemo, useState, type ReactElement } from "react";

import { FolderIcon } from "../art/icon.tsx";
import { HarnessMark } from "../harness/harness-mark.tsx";
import { featuredThemes } from "../theme/theme-named.ts";
import { clickPoint, revealTheme } from "../theme/theme-reveal.ts";
import { themeStore } from "../theme/theme-store.ts";
import { useThemeState } from "../theme/use-theme-choice.ts";
import { agentsSummary, readyHarnesses } from "./onboarding-agents-model.ts";
import { OnboardingAgents } from "./onboarding-agents.tsx";
import { WELCOME_LINE } from "./onboarding-copy.ts";
import { choiceKey, lookOptions } from "./onboarding-look-model.ts";
import { LookTiles } from "./onboarding-look-tiles.tsx";
import { OnboardingMachineRows } from "./onboarding-machine-row.tsx";
import type { MachineInfo } from "./onboarding-machines-model.ts";
import { OnboardingNotifyRow } from "./onboarding-notify-row.tsx";
import { CentredPage, PageHead, WideButton } from "./onboarding-page-parts.tsx";
import { OnboardingAddFolder, type OnboardingProjectItem } from "./onboarding-project.tsx";
import { SetupRow } from "./onboarding-row.tsx";
import type { FlowKind } from "./use-onboarding-device.ts";
import type { OnboardingScan } from "./use-onboarding-scan.ts";

export function WelcomePage(props: { onStart(): void }): ReactElement {
  return (
    <CentredPage title="Welcome to Markhor" line={WELCOME_LINE} drawMark>
      <WideButton label="Get started" onClick={props.onStart} />
    </CentredPage>
  );
}

export function LookPage(): ReactElement {
  const state = useThemeState();
  const options = useMemo(() => lookOptions(featuredThemes()), []);
  const chosen = choiceKey(state.choice);

  return (
    <>
      <PageHead title="Make it yours" line="Pick a look. You can change it any time in Settings." />
      <LookTiles
        options={options}
        chosen={chosen}
        onPick={(option, event) =>
          revealTheme(() => themeStore.choose(option.choice), clickPoint(event))
        }
      />
      {state.unsaved && (
        <p className="setup-note">This device would not save it; it lasts until reload.</p>
      )}
    </>
  );
}

export function MachinesPage(props: { infos: readonly MachineInfo[] }): ReactElement {
  return (
    <>
      <PageHead title="Your machines" line="Agents run here, and each one keeps its own chats." />
      <OnboardingMachineRows infos={props.infos} />
    </>
  );
}

export function AgentsPage(props: {
  scan: OnboardingScan;
  chatIds: ReadonlyMap<string, string>;
  onShowTerminal(chatId: string): void;
}): ReactElement {
  const summary = agentsSummary(props.scan.machines);

  return (
    <>
      <PageHead title="Your agents" line={summary.reason ?? summary.value} />
      <OnboardingAgents
        scan={props.scan}
        chatIds={props.chatIds}
        onShowTerminal={props.onShowTerminal}
      />
    </>
  );
}

function AddFolderAgain(): ReactElement {
  const [round, setRound] = useState(0);

  return <OnboardingAddFolder key={round} onDone={() => setRound(round + 1)} />;
}

export function ProjectPage(props: { projects: readonly OnboardingProjectItem[] }): ReactElement {
  return (
    <>
      <PageHead title="Your first project" line="A project is a folder on one of your machines." />
      {props.projects.length > 0 && (
        <ul className="setup-rows">
          {props.projects.map((project) => (
            <SetupRow key={project.projectId} label={project.name}>
              {project.envLabel}
            </SetupRow>
          ))}
        </ul>
      )}
      <AddFolderAgain />
    </>
  );
}

export function DonePage(props: {
  kind: FlowKind;
  canNotify: boolean;
  scan: OnboardingScan;
  projects: readonly OnboardingProjectItem[];
  onFinish(): void;
}): ReactElement {
  const first = props.projects[0];

  return (
    <CentredPage
      title="You're all set"
      line={first ? "Start your first chat." : "Add a folder to start your first chat."}
    >
      <ul className="setup-rows">
        {props.kind === "desktop" && (
          <SetupRow label="Agents">
            {readyHarnesses(props.scan.machines).map((harness) => (
              <HarnessMark key={harness} harness={harness} label="" size={15} />
            ))}
            {agentsSummary(props.scan.machines).value}
          </SetupRow>
        )}
        {props.kind === "desktop" && (
          <SetupRow label="Project">
            {first && <FolderIcon size={15} />}
            {first?.name ?? "None yet"}
          </SetupRow>
        )}
        {props.canNotify && <OnboardingNotifyRow kind={props.kind} />}
      </ul>
      <WideButton
        label={first ? "Start using Markhor" : "Add a project"}
        onClick={props.onFinish}
      />
    </CentredPage>
  );
}

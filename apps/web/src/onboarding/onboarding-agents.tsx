import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { terminalAccessQuery } from "../terminal/terminal-queries.ts";
import type { TerminalAnswer } from "../agents/agent-card-model.ts";
import type { AppSession } from "../app/app-session.ts";
import { AntigravityOnboardingRow } from "../antigravity/antigravity-onboarding-row.tsx";
import { AgentDock } from "./hero/dock/dock-figure.tsx";
import { agentsLine, type Machine } from "./onboarding-agents-model.ts";
import { plainAcp } from "./onboarding-acp-model.ts";
import { OnboardingAcpRow } from "./onboarding-acp-row.tsx";
import { OnboardingAgentRow } from "./onboarding-agent-row.tsx";
import type { OnboardingScan } from "./use-onboarding-scan.ts";

function answerOf(access: {
  data?: { permission: TerminalAnswer };
  isError: boolean;
}): TerminalAnswer | null {
  if (access.data !== undefined) {
    return access.data.permission;
  }

  return access.isError ? "unavailable" : null;
}

function retryLabel(scan: Machine["scan"], busy: boolean): string {
  if (scan.kind === "unreachable") {
    return "Retry";
  }

  return busy ? "Checking…" : "Check again";
}

type SectionProps = {
  machine: Machine;
  session: AppSession;
  problem: string | undefined;
  chatId: string | null;
  showLine: boolean;
  onRescan(): void;
  onShowTerminal(chatId: string): void;
};

function MachineAgents(props: SectionProps): ReactElement {
  const { machine, session } = props;
  const access = useQuery(terminalAccessQuery(session));
  const { scan } = machine;
  const dim = scan.kind === "found" && scan.rescanning;
  const retry = scan.kind === "unreachable" || scan.kind === "found";

  return (
    <section className="onboarding-machine" aria-label={machine.label} aria-busy={dim}>
      <div className="onboarding-machine-head">
        {props.showLine ? <p className="onboarding-line">{agentsLine(machine)}</p> : <span />}
        {retry && (
          <button
            type="button"
            className="button small quiet"
            disabled={dim}
            onClick={props.onRescan}
          >
            {retryLabel(scan, dim)}
          </button>
        )}
      </div>
      {props.problem !== undefined && (
        <p className="form-error" role="alert">
          {props.problem}
        </p>
      )}
      {scan.kind === "found" && (
        <ul className="onboarding-list" data-dim={dim} aria-label={`Agents on ${machine.label}`}>
          {scan.agents.map((view) => (
            <OnboardingAgentRow
              key={view.harness}
              session={session}
              view={view}
              permission={answerOf(access)}
              chatId={props.chatId}
              onShowTerminal={props.onShowTerminal}
            />
          ))}
          {plainAcp(machine.acp).map((entry) => (
            <OnboardingAcpRow key={entry.id} entry={entry} />
          ))}
          <AntigravityOnboardingRow session={session} />
        </ul>
      )}
    </section>
  );
}

export function OnboardingAgents(props: {
  scan: OnboardingScan;
  chatIds: ReadonlyMap<string, string>;
  onShowTerminal(chatId: string): void;
}): ReactElement {
  const environments = useEnvironments();

  return (
    <>
      <AgentDock machines={props.scan.machines} />
      {props.scan.machines.map((machine) => {
        const session = sessionFor(environments, machine.key);

        return session === null ? null : (
          <MachineAgents
            key={machine.key}
            machine={machine}
            session={session}
            problem={props.scan.problems.get(machine.key)}
            chatId={props.chatIds.get(machine.key) ?? null}
            showLine={props.scan.machines.length > 1}
            onRescan={() => props.scan.rescan(machine.key)}
            onShowTerminal={props.onShowTerminal}
          />
        );
      })}
    </>
  );
}

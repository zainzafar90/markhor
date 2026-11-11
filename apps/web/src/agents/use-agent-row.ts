import type { AppSession } from "../app/app-session.ts";
import type { AgentCliView } from "../contract/agent/agent-cli-contract.ts";
import { installPlan, loginPlan, type LinePlan, type TerminalAnswer } from "./agent-card-model.ts";
import { useAgentTerminal } from "./use-agent-terminal.ts";
import { useAgentUpdate, type AgentUpdateControl } from "./use-agent-update.ts";
import { useLoginTerminal, type LoginTerminal } from "./use-login-terminal.ts";

export type AgentRowState = {
  control: AgentUpdateControl;
  signing: LoginTerminal;
  installing: { busy: boolean; problem: string | null; run(): void };
  signIn: LinePlan;
  install: LinePlan;
  problem: string | null;
};

/* update, sign-in and install state for one CLI row */
export function useAgentRow(
  session: AppSession,
  view: AgentCliView,
  permission: TerminalAnswer | null,
  chatId: string | null,
  onShowTerminal: (chatId: string) => void,
): AgentRowState {
  const control = useAgentUpdate(session, view);
  const signIn = loginPlan(view, permission);
  const install = installPlan(view, permission, chatId);
  const signing = useLoginTerminal(session, signIn.kind === "login" ? signIn.command : null);
  const installing = useAgentTerminal(
    session,
    install.kind === "terminal" ? install : null,
    onShowTerminal,
  );
  const problem = control.problem ?? signing.problem ?? installing.problem;

  return { control, signing, installing, signIn, install, problem };
}

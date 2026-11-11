import { useEffect, useState, type ReactElement } from "react";

import { useSyncSnapshot } from "../app/app-context.tsx";
import type { AppSession } from "../app/app-session.ts";
import type { AcpAgent } from "../contract/agent/acp-agent-contract.ts";
import { DetailsIcon } from "../ui/icons.tsx";
import { IconButton } from "../ui/icon-button.tsx";
import { AgentRowShell } from "./agent-row-shell.tsx";
import { TerminalSurface } from "../terminal/terminal-surface.tsx";
import { acpFailureLine, acpStatusChip, acpVersionLine } from "./sign-in/acp-status-model.ts";
import { useAcpSignIn } from "./use-acp-sign-in.ts";

/* the server's nil sign-in chat id */
const SIGN_IN_CHAT = "00000000-0000-0000-0000-000000000000";
const OFF_TEXT = "Terminals are off for this device.";
const DONE_TEXT = "The login command ended. Send a message to try the agent again.";

function SignInCard(props: { session: AppSession; agent: AcpAgent }): ReactElement {
  const { agent } = props;
  const signIn = useAcpSignIn(props.session, agent.id);
  const [ended, setEnded] = useState(false);
  const [open, setOpen] = useState(false);
  const status = acpStatusChip(agent);
  const failure = acpFailureLine(agent);

  return (
    <AgentRowShell
      harness="acp"
      acpAgent={agent.id}
      name={agent.label}
      version={agent.status?.version}
      line={failure}
      status={status}
      actions={
        <>
          {signIn.terminalId === null ? (
            <button
              type="button"
              className="button agent-button"
              disabled={signIn.busy}
              onClick={() => {
                setEnded(false);
                signIn.start();
              }}
            >
              Sign in
            </button>
          ) : (
            <button type="button" className="button agent-button" onClick={signIn.finish}>
              Close
            </button>
          )}
          <IconButton label={open ? "Hide details" : "Details"} onClick={() => setOpen(!open)}>
            <span className="agent-chevron" data-open={open}>
              <DetailsIcon />
            </span>
          </IconButton>
        </>
      }
      below={
        <>
          {open && (
            <dl className="agent-details">
              <div className="agent-fact">
                <dt>Version</dt>
                <dd className="agent-mono">{acpVersionLine(agent)}</dd>
              </div>
            </dl>
          )}
          {signIn.terminalId !== null && (
            <div className="agents-sign-in-terminal">
              <TerminalSurface
                conversationId={SIGN_IN_CHAT}
                terminalId={signIn.terminalId}
                onGone={() => signIn.fail("The sign-in terminal is gone.")}
                onOff={() => signIn.fail(OFF_TEXT)}
                onEnded={() => setEnded(true)}
                onOpenPreview={() => undefined}
              />
            </div>
          )}
          {ended && signIn.terminalId !== null && <p className="agent-note">{DONE_TEXT}</p>}
          {signIn.problem !== null && (
            <p className="form-error agent-note" role="alert">
              {signIn.problem}
            </p>
          )}
        </>
      }
    />
  );
}

/* Antigravity has its own card */
export function AcpSignInCards(props: { session: AppSession }): ReactElement | null {
  const { environment } = useSyncSnapshot();
  const { sync } = props.session;

  useEffect(() => {
    void sync.refreshEnvironment();
  }, [sync]);

  const agents = (environment?.acp_agents ?? []).filter((agent) => agent.id !== "antigravity");

  if (agents.length === 0) {
    return null;
  }

  return (
    <>
      {agents.map((agent) => (
        <SignInCard key={agent.id} session={props.session} agent={agent} />
      ))}
    </>
  );
}

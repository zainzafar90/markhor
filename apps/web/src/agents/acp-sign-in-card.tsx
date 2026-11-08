import { useState, type ReactElement } from "react";

import { useSyncSnapshot } from "../app/app-context.tsx";
import type { AppSession } from "../app/app-session.ts";
import type { AcpAgent } from "../contract/agent/acp-agent-contract.ts";
import { HarnessMark } from "../harness/harness-mark.tsx";
import { TerminalSurface } from "../terminal/terminal-surface.tsx";
import { useAcpSignIn } from "./use-acp-sign-in.ts";

/* the server's nil chat id for sign-in terminals */
const SIGN_IN_CHAT = "00000000-0000-0000-0000-000000000000";
const OFF_TEXT = "Terminals are off for this device.";
const DONE_TEXT = "The login command ended. Send a message to try the agent again.";

function SignInCard(props: { session: AppSession; agent: AcpAgent }): ReactElement {
  const { agent } = props;
  const signIn = useAcpSignIn(props.session, agent.id);
  const [ended, setEnded] = useState(false);

  return (
    <li className="agents-card" aria-label={`${agent.label} sign-in`}>
      <div className="agents-card-head">
        <h3 className="agents-name">
          <HarnessMark harness="acp" acpAgent={agent.id} label="" size={14} />
          {agent.label}
        </h3>
      </div>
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
      {ended && signIn.terminalId !== null && <p className="agents-fix">{DONE_TEXT}</p>}
      {signIn.problem !== null && (
        <p className="form-error" role="alert">
          {signIn.problem}
        </p>
      )}
      <div className="agents-actions">
        {signIn.terminalId === null ? (
          <button
            type="button"
            className="button small"
            disabled={signIn.busy}
            onClick={() => {
              setEnded(false);
              signIn.start();
            }}
          >
            Sign in with a terminal
          </button>
        ) : (
          <button type="button" className="button small" onClick={signIn.finish}>
            Close
          </button>
        )}
      </div>
    </li>
  );
}

/* Antigravity has its own card */
export function AcpSignInCards(props: { session: AppSession }): ReactElement | null {
  const { environment } = useSyncSnapshot();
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

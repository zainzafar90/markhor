import { useState, type ReactElement } from "react";

import { AppSessionContext } from "../app/app-context.tsx";
import { TerminalSurface } from "../terminal/terminal-surface.tsx";
import { SIGN_IN_CHAT, type LoginTerminal } from "./use-login-terminal.ts";

const OFF_TEXT = "Terminals are off for this device.";
const DONE_TEXT = "The login command ended. Check the sign-in state again.";

function Panel(props: {
  login: LoginTerminal;
  terminalId: string;
  onEnded?: () => void;
}): ReactElement {
  const { login } = props;
  const [ended, setEnded] = useState(false);

  return (
    <AppSessionContext.Provider value={login.session}>
      <div className="agents-sign-in-terminal">
        <TerminalSurface
          conversationId={SIGN_IN_CHAT}
          terminalId={props.terminalId}
          onGone={() => login.fail("The sign-in terminal is gone.")}
          onOff={() => login.fail(OFF_TEXT)}
          onEnded={() => {
            setEnded(true);
            props.onEnded?.();
          }}
          onOpenPreview={() => undefined}
        />
        {ended && <p className="agents-fix">{DONE_TEXT}</p>}
        <button type="button" className="button small" onClick={login.close}>
          Close
        </button>
      </div>
    </AppSessionContext.Provider>
  );
}

/* keyed so a second sign-in starts unended */
export function LoginTerminalPanel(props: {
  login: LoginTerminal;
  onEnded?: () => void;
}): ReactElement | null {
  const { terminalId } = props.login;

  if (terminalId === null) {
    return null;
  }

  return <Panel key={terminalId} {...props} terminalId={terminalId} />;
}

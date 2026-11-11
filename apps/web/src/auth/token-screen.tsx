import { useId, useState, type FormEvent, type ReactElement } from "react";

import { HornMark } from "../onboarding/art/horn-mark.tsx";
import { inDesktopApp } from "../shell/shell-bridge.ts";
import { reasonHint, readPairInput } from "./pair-input.ts";

export function TokenScreen(props: {
  reason: string | null;
  onToken(token: string): void;
  onCode(code: string): void;
}): ReactElement {
  const inputId = useId();
  const [value, setValue] = useState("");
  const [invalid, setInvalid] = useState<string | null>(null);

  function submit(event: FormEvent): void {
    event.preventDefault();

    if (value.trim() === "") {
      return;
    }

    const input = readPairInput(value, window.location.origin);

    switch (input.kind) {
      case "code": {
        props.onCode(input.code);
        return;
      }
      case "token": {
        props.onToken(input.token);
        return;
      }
      case "invalid": {
        setInvalid(input.reason);
        return;
      }
    }
  }

  const reason = invalid ?? props.reason;
  const hint = reasonHint(reason, inDesktopApp());

  return (
    <main className="token-screen" data-tauri-drag-region="deep">
      <form className="token-card" onSubmit={submit}>
        <HornMark />
        <h1>Connect to Markhor</h1>
        <p>
          Open the link <code>markhor serve</code> printed, or paste that link or its token here.
        </p>
        {reason && (
          <p className="token-error" role="alert">
            {reason}
          </p>
        )}
        {hint && <p>{hint}</p>}
        <label htmlFor={inputId}>Pairing link or token</label>
        <input
          id={inputId}
          type="password"
          autoComplete="off"
          spellCheck={false}
          value={value}
          onChange={(event) => {
            setValue(event.target.value);
            setInvalid(null);
          }}
          autoFocus
        />
        <button type="submit" className="button primary" disabled={value.trim() === ""}>
          Connect
        </button>
      </form>
    </main>
  );
}

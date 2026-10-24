import { useId, useState, type FormEvent, type ReactElement } from "react";

export function TokenScreen(props: {
  reason: string | null;
  onToken(token: string): void;
}): ReactElement {
  const inputId = useId();
  const [value, setValue] = useState("");

  function submit(event: FormEvent): void {
    event.preventDefault();

    if (value.trim() !== "") {
      props.onToken(value.trim());
    }
  }

  return (
    <main className="token-screen">
      <form className="token-card" onSubmit={submit}>
        <h1>Connect to Zenro</h1>
        <p>
          Open the link <code>zenro serve</code> printed, or paste the token from it here.
        </p>
        {props.reason && (
          <p className="token-error" role="alert">
            {props.reason}
          </p>
        )}
        <label htmlFor={inputId}>Access token</label>
        <input
          id={inputId}
          type="password"
          autoComplete="off"
          spellCheck={false}
          value={value}
          onChange={(event) => setValue(event.target.value)}
          autoFocus
        />
        <button type="submit" className="button primary" disabled={value.trim() === ""}>
          Connect
        </button>
      </form>
    </main>
  );
}

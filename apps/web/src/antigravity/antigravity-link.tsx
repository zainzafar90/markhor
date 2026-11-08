import { useState, type FormEvent, type ReactElement } from "react";

import type { AntigravityControl } from "./use-antigravity.ts";

const GOOGLE_PAGE = "https://accounts.google.com/";

/* shown only for a link Google owns */
export function AntigravityLink(props: { control: AntigravityControl }): ReactElement | null {
  const { control } = props;
  const [pasted, setPasted] = useState("");
  const link = control.view?.authorization_url ?? null;

  if (link === null || !link.startsWith(GOOGLE_PAGE)) {
    return null;
  }

  function finish(event: FormEvent): void {
    event.preventDefault();
    control.complete(pasted.trim());
    setPasted("");
  }

  return (
    <form className="agents-fix" onSubmit={finish}>
      <p>
        <a href={link} target="_blank" rel="noopener noreferrer">
          Open the Google sign-in page
        </a>
        . On another computer the page ends on an address that does not load. Paste that address
        here.
      </p>
      <input
        type="text"
        className="input"
        aria-label="Redirect URL from the browser"
        placeholder="http://127.0.0.1:…"
        autoComplete="off"
        spellCheck={false}
        value={pasted}
        onChange={(event) => setPasted(event.target.value)}
      />
      <button
        type="submit"
        className="button small"
        disabled={control.working || pasted.trim() === ""}
      >
        Finish sign-in
      </button>
    </form>
  );
}

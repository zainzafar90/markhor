import { useId, useState, type FormEvent, type ReactElement } from "react";

import type { ServerOffer, ShellServers } from "../shell/shell-servers.ts";
import type { OtherServerLink } from "./other-server-link.ts";

function failureText(error: unknown): string {
  return typeof error === "string" && error !== "" ? error : "Could not switch servers.";
}

/* desktop app only: a link for a different server */
export function ServerOfferCard(props: {
  other: OtherServerLink;
  offer: ServerOffer;
  servers: ShellServers;
  onCancel(): void;
}): ReactElement {
  const nameId = useId();
  const { offer, other } = props;
  const fallback = offer.kind === "new" ? offer.defaultName : offer.name;
  const [name, setName] = useState(fallback);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const shown = name.trim() === "" ? fallback : name.trim();

  function submit(event: FormEvent): void {
    event.preventDefault();
    setBusy(true);
    setError(null);

    props.servers
      .switchAndPair(other.link, offer.kind === "new" ? shown : null)
      .catch((failure: unknown) => {
        setBusy(false);
        setError(failureText(failure));
      });
  }

  return (
    <main className="token-screen">
      <form className="token-card" onSubmit={submit}>
        <h1>Switch server?</h1>
        <p>
          This link is for <code>{other.host}</code>.{" "}
          {offer.kind === "known"
            ? `It is saved as ${offer.name}.`
            : "This app does not know it yet; it will be added."}
        </p>
        {error && (
          <p className="token-error" role="alert">
            {error}
          </p>
        )}
        {offer.kind === "new" && (
          <>
            <label htmlFor={nameId}>Name</label>
            <input
              id={nameId}
              type="text"
              autoComplete="off"
              maxLength={40}
              value={name}
              onChange={(event) => setName(event.target.value)}
            />
          </>
        )}
        <button type="submit" className="button primary" disabled={busy}>
          {busy ? "Switching…" : `Switch to ${shown} and pair`}
        </button>
        <button type="button" className="button" disabled={busy} onClick={props.onCancel}>
          Cancel
        </button>
      </form>
    </main>
  );
}

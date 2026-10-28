import { useId, useState, type FormEvent, type ReactElement } from "react";

import {
  readServerOffer,
  shellServers,
  type ServerOffer,
  type ShellServers,
} from "../shell/shell-servers.ts";
import { readOtherServerLink, type OtherServerLink } from "./other-server-link.ts";
import { OTHER_SERVER_REASON, readPairInput } from "./pair-input.ts";
import { ServerOfferCard } from "./server-offer.tsx";

interface Switching {
  other: OtherServerLink;
  offer: ServerOffer;
  servers: ShellServers;
}

export function TokenScreen(props: {
  reason: string | null;
  onToken(token: string): void;
  onCode(code: string): void;
}): ReactElement {
  const inputId = useId();
  const [value, setValue] = useState("");
  const [invalid, setInvalid] = useState<string | null>(null);
  const [switching, setSwitching] = useState<Switching | null>(null);

  async function offerSwitch(other: OtherServerLink, servers: ShellServers): Promise<void> {
    try {
      const offer = readServerOffer(await servers.offer(other.link));

      if (offer !== null) {
        setSwitching({ other, offer, servers });
        return;
      }
    } catch (error) {
      console.warn("zenro shell: server offer failed", error);
    }

    setInvalid(OTHER_SERVER_REASON);
  }

  function submit(event: FormEvent): void {
    event.preventDefault();

    if (value.trim() === "") {
      return;
    }

    const other = readOtherServerLink(value, window.location.origin);
    const servers = shellServers();

    if (other !== null && servers !== null) {
      void offerSwitch(other, servers);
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

  if (switching !== null) {
    return <ServerOfferCard {...switching} onCancel={() => setSwitching(null)} />;
  }

  return (
    <main className="token-screen">
      <form className="token-card" onSubmit={submit}>
        <h1>Connect to Zenro</h1>
        <p>
          Open the link <code>zenro serve</code> printed, or paste that link or its token here.
        </p>
        {reason && (
          <p className="token-error" role="alert">
            {reason}
          </p>
        )}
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

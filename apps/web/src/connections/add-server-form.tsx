import { useId, useState, type FormEvent, type ReactElement } from "react";

import { inMobileApp, MOBILE_PAIRING_DISABLED } from "../shell/mobile-shell.ts";
import { useEnvironments } from "../environments/environments-context.tsx";

export function AddServerForm(): ReactElement {
  const { pairing } = useEnvironments();
  const id = useId();
  const [link, setLink] = useState("");
  const [problem, setProblem] = useState<string | null>(null);
  const [pending, setPending] = useState(false);

  async function submit(event: FormEvent): Promise<void> {
    event.preventDefault();
    setPending(true);

    const result = await pairing.pair(link);

    setPending(false);
    setProblem(result);

    if (result === null) {
      setLink("");
    }
  }

  if (inMobileApp()) {
    return <p role="status">{MOBILE_PAIRING_DISABLED}</p>;
  }

  return (
    <form className="pair-form add-server" onSubmit={(event) => void submit(event)}>
      <label htmlFor={id}>Add a server</label>
      <input
        id={id}
        type="url"
        inputMode="url"
        autoComplete="off"
        spellCheck={false}
        placeholder="http://mac.tailnet.ts.net:7420/#pair=…"
        value={link}
        onChange={(event) => setLink(event.target.value)}
      />
      <p className="sidebar-hint">
        Paste the link markhor pair printed there. It works once; this device keeps its own token.
      </p>
      {problem && (
        <p className="form-error" role="alert">
          {problem}
        </p>
      )}
      <button type="submit" className="button small" disabled={pending || link.trim() === ""}>
        {pending ? "Adding…" : "Add server"}
      </button>
    </form>
  );
}

import { useId, useState, type FormEvent, type ReactElement } from "react";

import { inMobileApp, MOBILE_PAIRING_DISABLED } from "../shell/mobile-shell.ts";
import { useEnvironments } from "../environments/environments-context.tsx";

/* a button until asked; the link field opens in place */
export function AddServerForm(): ReactElement {
  const { pairing } = useEnvironments();
  const id = useId();
  const [open, setOpen] = useState(false);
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
      setOpen(false);
    }
  }

  if (inMobileApp()) {
    return <p role="status">{MOBILE_PAIRING_DISABLED}</p>;
  }

  if (!open) {
    return (
      <button type="button" className="button small add-server" onClick={() => setOpen(true)}>
        Add a server…
      </button>
    );
  }

  return (
    <form className="add-server-form" onSubmit={(event) => void submit(event)}>
      <label htmlFor={id}>Pairing link</label>
      <input
        id={id}
        className="settings-input"
        data-wide="true"
        type="url"
        inputMode="url"
        autoComplete="off"
        autoFocus
        spellCheck={false}
        placeholder="http://mac.tailnet.ts.net:7420/#pair=…"
        value={link}
        onChange={(event) => setLink(event.target.value)}
      />
      <p className="settings-note">
        Paste the link markhor pair printed there. It works once; this device keeps its own token.
      </p>
      {problem && (
        <p className="settings-problem" role="alert">
          {problem}
        </p>
      )}
      <div className="add-server-actions">
        <button type="submit" className="button small" disabled={pending || link.trim() === ""}>
          {pending ? "Adding…" : "Add server"}
        </button>
        <button type="button" className="button small quiet" onClick={() => setOpen(false)}>
          Cancel
        </button>
      </div>
    </form>
  );
}

import { useId, useState, type FormEvent, type ReactElement } from "react";

import { inMobileApp, MOBILE_PAIRING_DISABLED } from "../shell/mobile-shell.ts";
import { PlusIcon } from "../ui/icons.tsx";
import { useEnvironments } from "../environments/environments-context.tsx";

export function AddServerForm(): ReactElement {
  const { pairing } = useEnvironments();
  const id = useId();
  const noteId = useId();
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
    <form className="server-add" onSubmit={(event) => void submit(event)}>
      <div className="server-add-line">
        <label htmlFor={id} className="visually-hidden">
          Pairing link or address
        </label>
        <input
          id={id}
          className="settings-input"
          type="url"
          inputMode="url"
          autoComplete="off"
          spellCheck={false}
          placeholder="Paste a pairing link or address"
          aria-describedby={noteId}
          value={link}
          onChange={(event) => setLink(event.target.value)}
        />
        <button type="submit" className="button small" disabled={pending || link.trim() === ""}>
          <PlusIcon />
          {pending ? "Adding…" : "Add server"}
        </button>
      </div>
      <p id={noteId} className="panel-line">
        The link markhor pair prints works once; this device keeps its own token.
      </p>
      {problem && (
        <p className="settings-problem" role="alert">
          {problem}
        </p>
      )}
    </form>
  );
}

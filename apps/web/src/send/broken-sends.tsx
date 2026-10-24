import type { ReactElement } from "react";

import { useAppSession, useOutboxEntries } from "../app/app-context.tsx";
import type { BrokenSend } from "./send-entry.ts";

export function BrokenSends(): ReactElement | null {
  const { outbox } = useAppSession();
  const broken = useOutboxEntries().filter((entry): entry is BrokenSend => entry.kind === "broken");

  if (broken.length === 0) {
    return null;
  }

  return (
    <section className="broken-sends" role="alert" aria-label="Unreadable saved sends">
      {broken.map((entry) => (
        <div key={entry.storageKey} className="broken-send">
          <p>
            <strong>A saved message could not be read</strong> and will not be sent ({entry.reason}
            ).
          </p>
          <pre className="broken-raw">{entry.raw.slice(0, 200) || "(empty)"}</pre>
          <button
            type="button"
            className="button small"
            onClick={() => outbox.discard(entry.storageKey)}
          >
            Discard
          </button>
        </div>
      ))}
    </section>
  );
}

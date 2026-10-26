import type { ReactElement } from "react";

import type { PreviewServer } from "../contract/preview-contract.ts";
import { chipText } from "./preview-outcome.ts";

/* the dev servers this chat started; a tap opens one */
export function PreviewChips(props: {
  servers: readonly PreviewServer[];
  openPort: number | null;
  busy: boolean;
  onOpen(port: number): void;
}): ReactElement {
  if (props.servers.length === 0) {
    return (
      <p className="panel-muted preview-empty">
        No dev server found. Start one from a script or the terminal in this chat, or type a port
        below.
      </p>
    );
  }

  return (
    <ul className="preview-chips" aria-label="Dev servers in this chat">
      {props.servers.map((server) => (
        <li key={server.port}>
          <button
            type="button"
            className="button small"
            aria-pressed={server.port === props.openPort}
            disabled={props.busy}
            onClick={() => props.onOpen(server.port)}
          >
            {chipText(server)}
          </button>
        </li>
      ))}
    </ul>
  );
}

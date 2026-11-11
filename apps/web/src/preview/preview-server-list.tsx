import type { ReactElement } from "react";

import { CaretIcon } from "../art/icon.tsx";
import { StateArt } from "../art/state-art.tsx";
import type { PreviewServer } from "../contract/workspace/preview-contract.ts";

export function PreviewServerList(props: {
  servers: readonly PreviewServer[];
  onOpen(port: number): void;
}): ReactElement {
  if (props.servers.length === 0) {
    return (
      <StateArt title="No preview yet" className="preview-empty">
        <p>Type an address above, or run a dev server in this chat and it will show up here.</p>
      </StateArt>
    );
  }

  return (
    <section className="preview-servers" aria-labelledby="preview-servers-title">
      <h2 id="preview-servers-title" className="preview-servers-title">
        Local servers
      </h2>
      <ul className="preview-server-rows">
        {props.servers.map((server) => (
          <li key={server.port}>
            <button
              type="button"
              className="preview-server-row"
              onClick={() => props.onOpen(server.port)}
            >
              <span className="preview-server-dot" aria-hidden="true" />
              <span className="preview-server-text">
                <span className="preview-server-name">{server.label}</span>
                <span className="preview-server-address">{`localhost:${server.port}`}</span>
              </span>
              <span className="preview-server-open">
                Open
                <CaretIcon size={12} />
              </span>
            </button>
          </li>
        ))}
      </ul>
      <p className="preview-servers-hint">Or type a port or address above.</p>
    </section>
  );
}

import { useState, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { FileEditsSetting } from "../file-editor/file-edits-setting.tsx";
import type { MainView } from "../shell/use-main-view.ts";
import { WarmChatsSetting } from "../warm/warm-chats-setting.tsx";
import { ServerManage, ServerShortcuts } from "./server-actions.tsx";
import type { ProbeState } from "./server-probe.ts";
import { ServerRenameForm } from "./server-rename-form.tsx";
import { canManage, type ServerRow as Row } from "./server-rows.ts";
import { describeServer } from "./server-status.ts";

const KIND_NOTE = { current: "This server", peer: "Through this server", paired: "" };

function Facts(props: { probe: ProbeState | undefined }): ReactElement {
  const agents = props.probe?.kind === "online" ? props.probe.agents.join(", ") : "—";

  return (
    <dl className="server-facts">
      <div>
        <dt>Version</dt>
        <dd>Not reported</dd>
      </div>
      <div>
        <dt>Agents</dt>
        <dd>{agents === "" ? "None" : agents}</dd>
      </div>
    </dl>
  );
}

export function ServerRow(props: {
  row: Row;
  probe: ProbeState | undefined;
  session: AppSession | null;
  onOpenView(view: MainView): void;
  onRename(name: string | null): void;
  onToggleOff(): void;
  onRemove(): void;
}): ReactElement {
  const { row, session } = props;
  const [renaming, setRenaming] = useState(false);
  const status = describeServer(props.probe, row.off);
  const note = KIND_NOTE[row.kind];

  return (
    <li className="server-row" data-off={row.off}>
      <div className="server-head">
        <span
          className={`server-dot server-dot-${status.dot}`}
          role="img"
          aria-label={status.label}
        />
        <h3 className="server-name">{row.name}</h3>
        {note !== "" && <span className="state-pill">{note}</span>}
        <span className="server-state">{status.label}</span>
      </div>
      <p className="server-address">{row.address}</p>
      <Facts probe={row.off ? undefined : props.probe} />
      {renaming && (
        <ServerRenameForm
          initial={row.pairing?.name ?? row.name}
          onSave={(name) => {
            props.onRename(name);
            setRenaming(false);
          }}
          onCancel={() => setRenaming(false)}
        />
      )}
      <div className="server-actions">
        {session && <ServerShortcuts envKey={row.key} onOpenView={props.onOpenView} />}
        {canManage(row) && (
          <ServerManage
            off={row.off}
            onRename={() => setRenaming(true)}
            onToggleOff={props.onToggleOff}
            onRemove={props.onRemove}
          />
        )}
      </div>
      {session && (
        <details className="server-settings">
          <summary>Server settings</summary>
          <WarmChatsSetting session={session} />
          <FileEditsSetting session={session} />
        </details>
      )}
    </li>
  );
}

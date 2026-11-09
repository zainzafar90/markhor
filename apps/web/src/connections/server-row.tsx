import { useState, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { FileEditsSetting } from "../file-editor/file-edits-setting.tsx";
import { SettingsItem } from "../settings/page/settings-item.tsx";
import type { MainView } from "../shell/use-main-view.ts";
import { TerminalIdleSetting } from "../terminal/idle/terminal-idle-setting.tsx";
import { WarmChatsSetting } from "../warm/warm-chats-setting.tsx";
import { ServerActions } from "./server-actions.tsx";
import type { ProbeState } from "./server-probe.ts";
import { ServerRenameForm } from "./server-rename-form.tsx";
import { type ServerRow as Row } from "./server-rows.ts";
import { describeServer } from "./server-status.ts";

const KIND_NOTE = { current: "This server", peer: "Through this server", paired: "" };

function agentsText(probe: ProbeState | undefined, off: boolean): string | null {
  if (off || probe?.kind !== "online") {
    return null;
  }

  return probe.agents.length === 0 ? "No agents" : probe.agents.join(", ");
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
  const agents = agentsText(props.probe, row.off);

  return (
    <SettingsItem
      off={row.off}
      main={
        <>
          <span className="settings-item-title">
            <span
              className={`server-dot server-dot-${status.dot}`}
              role="img"
              aria-label={status.label}
            />
            {row.name}
            {note !== "" && <span className="state-pill">{note}</span>}
          </span>
          <p className="settings-item-meta">
            {status.label} · <span className="server-address">{row.address}</span>
            {agents !== null && ` · ${agents}`}
          </p>
        </>
      }
      actions={
        <ServerActions
          row={row}
          session={session}
          onOpenView={props.onOpenView}
          onRename={() => setRenaming(true)}
          onToggleOff={props.onToggleOff}
          onRemove={props.onRemove}
        />
      }
      below={
        <>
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
          {session && (
            <details className="server-settings">
              <summary>Server settings</summary>
              <WarmChatsSetting session={session} />
              <FileEditsSetting session={session} />
              <TerminalIdleSetting session={session} />
            </details>
          )}
        </>
      }
    />
  );
}

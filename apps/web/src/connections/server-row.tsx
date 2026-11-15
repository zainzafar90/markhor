import { useState, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { RouteControls } from "../environments/environments-context.tsx";
import { activeRoute } from "../environments/routes/pairing-routes.ts";
import { BackgroundTasksSetting } from "../background/background-tasks-setting.tsx";
import { IdleCompactionSetting } from "../cache-notice/idle-compaction-setting.tsx";
import { FileEditsSetting } from "../file-editor/file-edits-setting.tsx";
import type { MainView } from "../shell/use-main-view.ts";
import { TerminalIdleSetting } from "../terminal/idle/terminal-idle-setting.tsx";
import { WarmChatsSetting } from "../warm/warm-chats-setting.tsx";
import { ServerRoutes } from "./routes/server-routes.tsx";
import { ServerActions } from "./server-actions.tsx";
import { ComputerIcon, ServerIcon } from "./panel-icons.tsx";
import { PanelTile } from "./panel-tile.tsx";
import { ServerAgents } from "./server-agents.tsx";
import "./server-row.css";
import type { ProbeState } from "./server-probe.ts";
import { ServerRenameForm } from "./server-rename-form.tsx";
import { type ServerRow as Row } from "./server-rows.ts";
import { describeServer } from "./server-status.ts";

const KIND_NOTE = { current: "This server", peer: "Through this server", paired: "" };

export function ServerRow(props: {
  row: Row;
  probe: ProbeState | undefined;
  session: AppSession | null;
  onOpenView(view: MainView): void;
  onRename(name: string | null): void;
  routes: RouteControls;
  onToggleOff(): void;
  onRemove(): void;
}): ReactElement {
  const { row, session } = props;
  const [renaming, setRenaming] = useState(false);
  const status = describeServer(props.probe, row.off);
  const note = KIND_NOTE[row.kind];

  return (
    <li className="panel-row server-row" data-off={row.off ? "true" : undefined}>
      <PanelTile
        dot={
          <span
            className={`server-dot server-dot-${status.dot}`}
            role="img"
            aria-label={status.label}
          />
        }
      >
        {row.kind === "current" ? <ComputerIcon /> : <ServerIcon />}
      </PanelTile>
      <div className="panel-main">
        <span className="panel-name">
          {row.name}
          {note !== "" && <span className="panel-label">{note}</span>}
        </span>
        <p className="panel-line">
          {status.label} ·{" "}
          <span className="panel-mono">{row.pairing ? activeRoute(row.pairing) : row.address}</span>
        </p>
      </div>
      <ServerAgents probe={props.probe} off={row.off} />
      <div className="panel-actions">
        <ServerActions
          row={row}
          session={session}
          onOpenView={props.onOpenView}
          onRename={() => setRenaming(true)}
          onToggleOff={props.onToggleOff}
          onRemove={props.onRemove}
        />
      </div>
      <div className="server-row-below">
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
        {row.pairing && <ServerRoutes pairing={row.pairing} routes={props.routes} />}
        {session && (
          <details className="server-settings">
            <summary>Server settings</summary>
            <WarmChatsSetting session={session} />
            <BackgroundTasksSetting session={session} />
            <IdleCompactionSetting session={session} />
            <FileEditsSetting session={session} />
            <TerminalIdleSetting session={session} />
          </details>
        )}
      </div>
    </li>
  );
}

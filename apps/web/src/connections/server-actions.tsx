import type { ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { SettingsMenu } from "../settings/page/settings-menu.tsx";
import { settingsView, type MainView } from "../shell/use-main-view.ts";
import type { MenuItem } from "../ui/menu.tsx";
import { canManage, type ServerRow } from "./server-rows.ts";

function openItems(envKey: string, open: (view: MainView) => void): MenuItem[] {
  return [
    {
      id: "worktrees",
      label: "Worktrees",
      run: () => open({ kind: "worktrees", envKey, projectId: null }),
    },
    { id: "usage", label: "Usage", run: () => open({ kind: "usage", envKey }) },
    { id: "schedule", label: "Schedule", run: () => open({ kind: "schedule", envKey }) },
    { id: "agents", label: "Agents", run: () => open(settingsView("agents", { envKey })) },
  ];
}

function manageItems(row: ServerRow, onToggleOff: () => void, onRemove: () => void): MenuItem[] {
  return [
    { id: "toggle", label: row.off ? "Switch on" : "Switch off", run: onToggleOff },
    { id: "remove", label: "Remove…", danger: true, run: onRemove },
  ];
}

/* Open lists the server's views; the dots hold what changes it */
export function ServerActions(props: {
  row: ServerRow;
  /* a switched-off server has no session to open */
  session: AppSession | null;
  onOpenView(view: MainView): void;
  onRename(): void;
  onToggleOff(): void;
  onRemove(): void;
}): ReactElement {
  const { row } = props;
  const manage = canManage(row);

  return (
    <>
      {props.session && (
        <SettingsMenu label={`Open for ${row.name}`} items={openItems(row.key, props.onOpenView)}>
          Open
        </SettingsMenu>
      )}
      {manage && (
        <>
          <button type="button" className="button small quiet" onClick={props.onRename}>
            Rename
          </button>
          <SettingsMenu
            label={`More for ${row.name}`}
            items={manageItems(row, props.onToggleOff, props.onRemove)}
          />
        </>
      )}
    </>
  );
}

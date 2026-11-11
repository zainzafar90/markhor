import type { ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { SettingsMenu } from "../settings/page/settings-menu.tsx";
import { SettingsSwitch } from "../settings/page/settings-switch.tsx";
import { settingsView, type MainView } from "../shell/use-main-view.ts";
import { RenameIcon } from "../ui/icons.tsx";
import { IconButton } from "../ui/icon-button.tsx";
import type { MenuItem } from "../ui/menu.tsx";
import { ServerMoreMenu } from "./server-more-menu.tsx";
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

function Chevron(): ReactElement {
  return (
    <svg
      viewBox="0 0 16 16"
      width="14"
      height="14"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.5"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="m4.5 6.5 3.5 3.5 3.5-3.5" />
    </svg>
  );
}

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

  return (
    <>
      {props.session && (
        <SettingsMenu label={`Open for ${row.name}`} items={openItems(row.key, props.onOpenView)}>
          Open <Chevron />
        </SettingsMenu>
      )}
      {canManage(row) && (
        <>
          <IconButton label={`Rename ${row.name}`} onClick={props.onRename}>
            <RenameIcon />
          </IconButton>
          <SettingsSwitch
            label={`Use ${row.name}`}
            checked={!row.off}
            onChange={props.onToggleOff}
          />
          <ServerMoreMenu
            label={`More for ${row.name}`}
            items={[{ id: "remove", label: "Remove…", danger: true, run: props.onRemove }]}
          />
        </>
      )}
    </>
  );
}

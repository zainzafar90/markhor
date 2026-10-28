import type { ReactElement } from "react";

import type { MainView } from "../shell/use-main-view.ts";

const SHORTCUTS: readonly { label: string; open(envKey: string): MainView }[] = [
  {
    label: "Worktrees",
    open: (envKey: string): MainView => ({ kind: "worktrees", envKey, projectId: null }),
  },
  { label: "Usage", open: (envKey: string): MainView => ({ kind: "usage", envKey }) },
  { label: "Schedule", open: (envKey: string): MainView => ({ kind: "schedule", envKey }) },
  { label: "Agents", open: (envKey: string): MainView => ({ kind: "agents", envKey }) },
];

/* a switched-off server has no session to open */
export function ServerShortcuts(props: {
  envKey: string;
  onOpenView(view: MainView): void;
}): ReactElement {
  return (
    <>
      {SHORTCUTS.map((shortcut) => (
        <button
          key={shortcut.label}
          type="button"
          className="button small quiet"
          onClick={() => props.onOpenView(shortcut.open(props.envKey))}
        >
          {shortcut.label}
        </button>
      ))}
    </>
  );
}

export function ServerManage(props: {
  off: boolean;
  onRename(): void;
  onToggleOff(): void;
  onRemove(): void;
}): ReactElement {
  return (
    <>
      <button type="button" className="button small quiet" onClick={props.onRename}>
        Rename
      </button>
      <button type="button" className="button small quiet" onClick={props.onToggleOff}>
        {props.off ? "Switch on" : "Switch off"}
      </button>
      <button type="button" className="button small quiet server-remove" onClick={props.onRemove}>
        Remove
      </button>
    </>
  );
}

import type { ReactElement } from "react";

import { SettingsRow } from "../../page/settings-row.tsx";
import { WorkingShelfRow } from "./working-shelf-row.tsx";
import { SidebarKeepPrsRow, SidebarShelveRow } from "./sidebar-shelve-row.tsx";
import { SidebarConfirmRow } from "./sidebar-confirm-row.tsx";
import { UnpinConfirmRow } from "./unpin-confirm-row.tsx";
import { SettingsSelect } from "../../page/settings-select.tsx";
import { saveProjectOrder, useProjectOrder } from "../../../sidebar/sidebar-project-order.ts";
import {
  CHAT_GROUPINGS,
  CHAT_SORTS,
  chatGroupingSetting,
  chatSortSetting,
  type ChatGrouping,
  type ChatSort,
} from "../../../sidebar/sidebar-view-settings.ts";

const SORT_LABELS: Record<ChatSort, string> = {
  activity: "Last activity",
  created: "Created",
  name: "Name",
};

const GROUPING_LABELS: Record<ChatGrouping, string> = {
  project: "By project",
  status: "By status",
  flat: "One list",
};

function choicesOf<T extends string>(
  values: readonly T[],
  labels: Record<T, string>,
): { value: T; label: string }[] {
  return values.map((value) => ({ value, label: labels[value] }));
}

export function SidebarViewRows(): ReactElement {
  const order = useProjectOrder();

  return (
    <>
      <SettingsRow title="Sidebar sort" note="How chats are ordered in each list.">
        <SettingsSelect
          label="Sidebar sort"
          value={chatSortSetting.use()}
          choices={choicesOf(CHAT_SORTS, SORT_LABELS)}
          onChange={(next) => {
            if (!chatSortSetting.set(next)) {
              console.warn("markhor: sidebar sort not saved");
            }
          }}
        />
      </SettingsRow>
      <SettingsRow
        title="Sidebar grouping"
        note="Pinned chats stay on top. By status and One list merge projects into one list."
      >
        <SettingsSelect
          label="Sidebar grouping"
          value={chatGroupingSetting.use()}
          choices={choicesOf(CHAT_GROUPINGS, GROUPING_LABELS)}
          onChange={(next) => {
            if (!chatGroupingSetting.set(next)) {
              console.warn("markhor: sidebar grouping not saved");
            }
          }}
        />
      </SettingsRow>
      <SettingsRow
        title="Project order"
        note="Drag a project, or use its menu, to set the order. Reset returns to most recent first."
      >
        <button
          type="button"
          className="button small"
          disabled={order.length === 0}
          onClick={() => {
            if (!saveProjectOrder([])) {
              console.warn("markhor: project order not reset");
            }
          }}
        >
          Reset
        </button>
      </SettingsRow>
      <WorkingShelfRow />
      <SidebarShelveRow />
      <SidebarKeepPrsRow />
      <SidebarConfirmRow />
      <UnpinConfirmRow />
    </>
  );
}

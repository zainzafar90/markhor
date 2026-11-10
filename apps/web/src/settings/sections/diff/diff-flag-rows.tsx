import type { ReactElement } from "react";

import {
  diffAltColorsFlag,
  diffCollapsedFlag,
  diffHideTestsFlag,
  diffIgnoreSpaceFlag,
  diffSplitFlag,
  diffWrapFlag,
} from "../../../git/diff-view/diff-view-prefs.ts";
import { codeWrapFlag, useFlag, type FlagStore } from "../../../markdown/rich/rich-flag-store.ts";
import { SettingsRow } from "../../page/settings-row.tsx";
import { SettingsSwitch } from "../../page/settings-switch.tsx";

export function FlagRow(props: { title: string; note: string; flag: FlagStore }): ReactElement {
  const on = useFlag(props.flag);

  return (
    <SettingsRow title={props.title} note={props.note}>
      <SettingsSwitch
        label={props.title}
        checked={on}
        onChange={(next) => {
          if (!props.flag.set(next)) {
            console.warn(`markhor: ${props.title} not saved`);
          }
        }}
      />
    </SettingsRow>
  );
}

export function DiffFlagRows(): ReactElement {
  return (
    <>
      <FlagRow
        title="Side by side diffs"
        note="Old and new next to each other. The diff bar can still flip it."
        flag={diffSplitFlag}
      />
      <FlagRow
        title="Wrap long diff lines"
        note="Off scrolls sideways instead."
        flag={diffWrapFlag}
      />
      <FlagRow
        title="Ignore whitespace in diffs"
        note="Hides lines that only changed in spacing."
        flag={diffIgnoreSpaceFlag}
      />
      <FlagRow
        title="Hide test files in diffs"
        note="Keeps test files out of the file list."
        flag={diffHideTestsFlag}
      />
      <FlagRow
        title="Blue and orange diff colors"
        note="Replaces red and green, easier with color blindness."
        flag={diffAltColorsFlag}
      />
      <FlagRow
        title="Collapse diff files"
        note="Files start closed. Click a file to open it."
        flag={diffCollapsedFlag}
      />
      <FlagRow
        title="Wrap long code lines"
        note="Code blocks in replies start wrapped. Each block can still switch."
        flag={codeWrapFlag}
      />
    </>
  );
}

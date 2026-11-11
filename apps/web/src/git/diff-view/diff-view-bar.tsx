import type { ReactElement } from "react";

import { DiffFindBar } from "./find/diff-find-bar.tsx";
import type { FlagStore } from "../../markdown/rich/rich-flag-store.ts";
import {
  diffAltColorsFlag,
  diffHideTestsFlag,
  diffIgnoreSpaceFlag,
  diffSplitFlag,
  diffWrapFlag,
  useDiffViewPrefs,
} from "./diff-view-prefs.ts";

function Toggle(props: { label: string; on: boolean; flag: FlagStore }): ReactElement {
  return (
    <button
      type="button"
      className="button small quiet"
      aria-pressed={props.on}
      onClick={() => props.flag.set(!props.on)}
    >
      {props.label}
    </button>
  );
}

export type ViewedCount = { viewed: number; total: number };

/* shared by every diff list; per-device choices */
export function DiffViewBar(props: {
  hasTests: boolean;
  rendered: object;
  viewed?: ViewedCount;
}): ReactElement {
  const prefs = useDiffViewPrefs();

  return (
    <>
      <DiffFindBar rendered={props.rendered} />
      <div className="diff-view-bar" role="toolbar" aria-label="Diff view">
        {props.viewed && (
          <span className="diff-view-count tabular" aria-live="polite">
            Viewed {props.viewed.viewed}/{props.viewed.total}
          </span>
        )}
        <Toggle label="Split" on={prefs.split} flag={diffSplitFlag} />
        <Toggle label="Wrap" on={prefs.wrap} flag={diffWrapFlag} />
        <Toggle label="Ignore whitespace" on={prefs.ignoreSpace} flag={diffIgnoreSpaceFlag} />
        <Toggle label="Blue and orange" on={prefs.altColors} flag={diffAltColorsFlag} />
        {(props.hasTests || prefs.hideTests) && (
          <Toggle label="Hide tests" on={prefs.hideTests} flag={diffHideTestsFlag} />
        )}
      </div>
    </>
  );
}

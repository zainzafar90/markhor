import { createFlagStore, useFlag } from "../../markdown/rich/rich-flag-store.ts";
import { deviceStorage } from "../../settings/device-storage.ts";

export const diffSplitFlag = createFlagStore("markhor.diff-split", deviceStorage);
export const diffWrapFlag = createFlagStore("markhor.diff-wrap", deviceStorage);
export const diffIgnoreSpaceFlag = createFlagStore("markhor.diff-ignore-space", deviceStorage);
export const diffHideTestsFlag = createFlagStore("markhor.diff-hide-tests", deviceStorage);
export const diffAltColorsFlag = createFlagStore("markhor.diff-alt-colors", deviceStorage);

export const diffCollapsedFlag = createFlagStore("markhor.diff-collapsed", deviceStorage);

export type DiffViewPrefs = {
  split: boolean;
  wrap: boolean;
  ignoreSpace: boolean;
  hideTests: boolean;
  altColors: boolean;
};

export function useDiffViewPrefs(): DiffViewPrefs {
  return {
    split: useFlag(diffSplitFlag),
    wrap: useFlag(diffWrapFlag),
    ignoreSpace: useFlag(diffIgnoreSpaceFlag),
    hideTests: useFlag(diffHideTestsFlag),
    altColors: useFlag(diffAltColorsFlag),
  };
}

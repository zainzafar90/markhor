import { createFlagStore } from "../../markdown/rich/rich-flag-store.ts";
import { deviceStorage } from "../../settings/device-storage.ts";

/* on means a lone server stays closed */
export const loneHoldFlag = createFlagStore("markhor.preview.lone-hold", deviceStorage);

/* on: local links open in pane */
export const linkInPaneFlag = createFlagStore("markhor.preview.link-in-pane", deviceStorage);

type ClickKeys = {
  button: number;
  metaKey: boolean;
  ctrlKey: boolean;
  shiftKey: boolean;
  altKey: boolean;
};

/* modified clicks keep their browser meaning */
export function opensInPane(on: boolean, click: ClickKeys): boolean {
  return (
    on && click.button === 0 && !click.metaKey && !click.ctrlKey && !click.shiftKey && !click.altKey
  );
}

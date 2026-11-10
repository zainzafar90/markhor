import { createFlagStore } from "../../markdown/rich/rich-flag-store.ts";
import { deviceStorage } from "../../settings/device-storage.ts";

/* on means a lone server stays closed */
export const loneHoldFlag = createFlagStore("markhor.preview.lone-hold", deviceStorage);

import type { ReactElement } from "react";

import { changesMenuItems, type MenuArgs } from "./changes-menu-items.ts";
import { DetailsMenu } from "./details-menu.tsx";

export type { Tray } from "./changes-menu-items.ts";

export function ChangesMoreMenu(props: MenuArgs): ReactElement {
  return <DetailsMenu label="More changes actions" items={changesMenuItems(props)} />;
}

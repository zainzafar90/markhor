import { useState, type ReactElement } from "react";

import { lazyPane } from "../ui/lazy-pane.tsx";
import { noteFindOpener } from "./find-opener.ts";
import type { FindStore } from "./find-types.ts";

const FindBar = lazyPane(
  () => import("./find-bar.tsx"),
  (module) => module.FindBar,
);

export function LazyFindBar(props: { find: FindStore }): ReactElement {
  useState(noteFindOpener);

  return <FindBar find={props.find} />;
}

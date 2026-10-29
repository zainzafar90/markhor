import { lazy, Suspense, type ReactElement } from "react";

import type { FindStore } from "./find-types.ts";

const FindBar = lazy(() =>
  import("./find-bar.tsx").then((module) => ({ default: module.FindBar })),
);

export function LazyFindBar(props: { find: FindStore }): ReactElement {
  return (
    <Suspense fallback={null}>
      <FindBar find={props.find} />
    </Suspense>
  );
}

import { lazy, Suspense, type ReactElement } from "react";

import type { MockApi } from "../mock/mock-api.ts";

/* dev builds only; production drops these chunks */
const MockControls = import.meta.env.DEV
  ? lazy(() =>
      import("../mock/controls/mock-controls.tsx").then((module) => ({
        default: module.MockControls,
      })),
    )
  : null;
const PerfPanel = import.meta.env.DEV
  ? lazy(() => import("../perf/perf-panel.tsx").then((module) => ({ default: module.PerfPanel })))
  : null;

export function DevPanels(props: {
  mock: MockApi | null;
  mockExtras: readonly MockApi[];
  perf: boolean;
}): ReactElement {
  return (
    <Suspense fallback={null}>
      {MockControls && props.mock && <MockControls mock={props.mock} extras={props.mockExtras} />}
      {PerfPanel && props.perf && <PerfPanel />}
    </Suspense>
  );
}

import { createElement, lazy, useState, type ComponentType, type ReactElement } from "react";

import { loadOnce } from "../../shell/load-once.ts";

export type Warm<Props extends object> = {
  load(): Promise<{ default: ComponentType<Props> }>;
  Pane(props: Props): ReactElement;
};

/* loaded chunk skips lazy's first suspend */
export function lazyWarm<Props extends object>(
  importer: () => Promise<ComponentType<Props>>,
): Warm<Props> {
  let ready: ComponentType<Props> | null = null;
  const load = loadOnce(() =>
    importer().then((component) => {
      ready = component;

      return { default: component };
    }),
  );
  const Lazy = lazy(load);

  /* keep first choice; avoid remount */
  function PaneView(props: Props): ReactElement {
    const [Chosen] = useState<ComponentType<Props>>(() => ready ?? Lazy);

    return createElement(Chosen, props);
  }

  return { load, Pane: PaneView };
}

import {
  createElement,
  lazy,
  Suspense,
  useState,
  type ComponentType,
  type ReactElement,
} from "react";

import { loadOnce } from "../../shell/load-once.ts";
import { LazyLoadBoundary, RetryNotice, type FailureProps } from "./lazy-load-boundary.ts";

export type Warm<Props extends object> = {
  load(): Promise<{ default: ComponentType<Props> }>;
  Pane(props: Props): ReactElement;
};

export type WarmOptions<Props extends object> = {
  label: string;
  /* own null Suspense, so nothing suspends the parent */
  quiet?: boolean;
  /* undefined: Retry notice; null: show nothing */
  failure?: ComponentType<FailureProps<Props>> | null;
};

/* loaded chunk skips lazy's first suspend */
export function lazyWarm<Props extends object>(
  importer: () => Promise<ComponentType<Props>>,
  options: WarmOptions<Props>,
): Warm<Props> {
  let ready: ComponentType<Props> | null = null;
  const load = loadOnce(() =>
    importer().then((component) => {
      ready = component;

      return { default: component };
    }),
  );
  let Lazy = lazy(load);

  /* rejected lazy stays rejected */
  function renew(): void {
    Lazy = lazy(load);
  }

  const failure = options.failure === undefined ? RetryNotice : options.failure;

  /* keep first choice; avoid remount */
  function PaneView(props: Props): ReactElement {
    const [Chosen] = useState<ComponentType<Props>>(() => ready ?? Lazy);
    const view = createElement(Chosen, props);

    return options.quiet ? createElement(Suspense, { fallback: null }, view) : view;
  }

  function Pane(props: Props): ReactElement {
    const [attempt, setAttempt] = useState(0);
    function onRetry(): void {
      renew();
      setAttempt((count) => count + 1);
    }

    return createElement(
      LazyLoadBoundary<Props>,
      { key: attempt, label: options.label, props, failure, onRetry },
      createElement(PaneView, props),
    );
  }

  return { load, Pane };
}

import {
  Component,
  createElement,
  type ComponentType,
  type PropsWithChildren,
  type ReactElement,
  type ReactNode,
} from "react";

/* retries: Retry presses so far */
export type FailureProps<Props> = Props & { onRetry(): void; retries: number };

export type BoundaryProps<Props extends object> = {
  label: string;
  props: Props;
  failure: ComponentType<FailureProps<Props>> | null;
  onRetry(): void;
  retries: number;
};

/* a failed chunk stays local to its feature */
export class LazyLoadBoundary<Props extends object> extends Component<
  PropsWithChildren<BoundaryProps<Props>>,
  { failed: boolean }
> {
  override state = { failed: false };

  static getDerivedStateFromError(): { failed: boolean } {
    return { failed: true };
  }

  override componentDidCatch(error: Error): void {
    console.warn(`markhor: ${this.props.label} failed to load`, error);
  }

  override render(): ReactNode {
    if (!this.state.failed) {
      return this.props.children;
    }

    const { failure, props, onRetry, retries } = this.props;

    return failure ? createElement(failure, { ...props, onRetry, retries }) : null;
  }
}

export function RetryNotice(props: { onRetry(): void; retries: number }): ReactElement {
  const reload = props.retries > 0;

  return createElement(
    "p",
    { role: "alert", className: "pane-load-failed" },
    "Could not load this. ",
    createElement(
      "button",
      {
        type: "button",
        className: "link-button",
        onClick: reload ? () => window.location.reload() : props.onRetry,
      },
      reload ? "Reload" : "Retry",
    ),
  );
}

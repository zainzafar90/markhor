import {
  Component,
  createElement,
  type ComponentType,
  type PropsWithChildren,
  type ReactElement,
  type ReactNode,
} from "react";

export type FailureProps<Props> = Props & { onRetry(): void };

export type BoundaryProps<Props extends object> = {
  label: string;
  props: Props;
  failure: ComponentType<FailureProps<Props>> | null;
  onRetry(): void;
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

    const { failure, props, onRetry } = this.props;

    return failure ? createElement(failure, { ...props, onRetry }) : null;
  }
}

export function RetryNotice(props: { onRetry(): void }): ReactElement {
  return createElement(
    "p",
    { role: "alert", className: "pane-load-failed" },
    "Couldn't load. ",
    createElement(
      "button",
      { type: "button", className: "link-button", onClick: props.onRetry },
      "Retry",
    ),
  );
}

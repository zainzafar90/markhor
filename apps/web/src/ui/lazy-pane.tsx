import {
  Component,
  lazy,
  Suspense,
  useState,
  type ComponentType,
  type ReactElement,
  type ReactNode,
} from "react";

type BoundaryProps = { onRetry(): void; children: ReactNode };

class PaneBoundary extends Component<BoundaryProps, { failed: boolean }> {
  override state = { failed: false };

  static getDerivedStateFromError(): { failed: boolean } {
    return { failed: true };
  }

  override componentDidCatch(error: Error): void {
    console.warn("markhor: a pane failed to load", error);
  }

  override render(): ReactNode {
    if (!this.state.failed) {
      return this.props.children;
    }

    return (
      <p role="alert" className="pane-load-failed">
        Couldn't load.{" "}
        <button
          type="button"
          className="link-button"
          onClick={() => {
            this.setState({ failed: false });
            this.props.onRetry();
          }}
        >
          Retry
        </button>
      </p>
    );
  }
}

/* a failed import shows Retry, which imports again */
export function lazyPane<M, P extends object>(
  load: () => Promise<M>,
  pick: (module: M) => ComponentType<P>,
): ComponentType<P> {
  const open = (): Promise<{ default: ComponentType<P> }> =>
    load().then((module) => ({ default: pick(module) }));
  let Loaded = lazy(open);

  return function Pane(props: P): ReactElement {
    const [, setAttempt] = useState(0);

    function retry(): void {
      Loaded = lazy(open);
      setAttempt((attempt) => attempt + 1);
    }

    return (
      <PaneBoundary onRetry={retry}>
        <Suspense fallback={null}>
          <Loaded {...props} />
        </Suspense>
      </PaneBoundary>
    );
  };
}

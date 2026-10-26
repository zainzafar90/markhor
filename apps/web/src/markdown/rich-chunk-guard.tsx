import {
  Component,
  createElement,
  memo,
  Suspense,
  type ComponentType,
  type ReactElement,
  type ReactNode,
} from "react";

import { retryableChunk } from "./rich-chunk-retry.ts";

type BoundaryProps = { plain: ReactNode; renew(): void; children: ReactNode };

/* a failed chunk shows the plain content; reconnecting tries again */
class ChunkBoundary extends Component<BoundaryProps, { failed: boolean }> {
  override state = { failed: false };

  static getDerivedStateFromError(): { failed: boolean } {
    return { failed: true };
  }

  override componentDidMount(): void {
    window.addEventListener("online", this.retry);
  }

  override componentWillUnmount(): void {
    window.removeEventListener("online", this.retry);
  }

  override componentDidCatch(error: unknown): void {
    console.warn("zenro: a rich view could not load; showing the plain content", error);
    this.props.renew();
  }

  retry = (): void => {
    if (this.state.failed) {
      this.setState({ failed: false });
    }
  };

  override render(): ReactNode {
    return this.state.failed ? this.props.plain : this.props.children;
  }
}

/* lazy view whose plain stand-in shows while loading and after a failed load */
export function guardedLazy<M, P extends object>(
  load: () => Promise<M>,
  pick: (module: M) => ComponentType<P>,
  plain: (props: P) => ReactNode,
): ComponentType<P> {
  const chunk = retryableChunk<P>(() => load().then((module) => ({ default: pick(module) })));
  const Loaded = (props: P): ReactElement => createElement(chunk.component(), props);

  return memo(function Guarded(props: P): ReactElement {
    return (
      <ChunkBoundary plain={plain(props)} renew={chunk.renew}>
        <Suspense fallback={plain(props)}>
          <Loaded {...props} />
        </Suspense>
      </ChunkBoundary>
    );
  });
}

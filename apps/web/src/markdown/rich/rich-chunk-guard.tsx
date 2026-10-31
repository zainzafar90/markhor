import {
  Component,
  lazy,
  memo,
  Suspense,
  type ComponentType,
  type ReactElement,
  type ReactNode,
} from "react";

import { reportingLoad } from "./rich-chunk-failure.ts";

type BoundaryProps = { plain: ReactNode; children: ReactNode };

/* a failed chunk shows the plain content; the notice offers a reload */
class ChunkBoundary extends Component<BoundaryProps, { failed: boolean }> {
  override state = { failed: false };

  static getDerivedStateFromError(): { failed: boolean } {
    return { failed: true };
  }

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
  const Loaded = lazy(reportingLoad(() => load().then((module) => ({ default: pick(module) }))));

  return memo(function Guarded(props: P): ReactElement {
    const standIn = plain(props);

    return (
      <ChunkBoundary plain={standIn}>
        <Suspense fallback={standIn}>
          <Loaded {...props} />
        </Suspense>
      </ChunkBoundary>
    );
  });
}

import { lazy, Suspense, type ComponentProps, type ReactElement } from "react";

const RewindDialog = lazy(() =>
  import("./rewind-dialog.tsx").then((module) => ({ default: module.RewindDialog })),
);

export function LazyRewindDialog(props: ComponentProps<typeof RewindDialog>): ReactElement {
  return (
    <Suspense fallback={null}>
      <RewindDialog {...props} />
    </Suspense>
  );
}

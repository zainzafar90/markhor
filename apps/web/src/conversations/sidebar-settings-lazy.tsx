import { lazy, Suspense, type ComponentProps, type ReactElement } from "react";

const SidebarSettings = lazy(() =>
  import("./sidebar-settings.tsx").then((module) => ({ default: module.SidebarSettings })),
);

/* settings stay off the first paint */
export function LazySidebarSettings(props: ComponentProps<typeof SidebarSettings>): ReactElement {
  return (
    <Suspense fallback={null}>
      <SidebarSettings {...props} />
    </Suspense>
  );
}

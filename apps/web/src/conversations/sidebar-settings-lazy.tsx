import { lazyPane } from "../ui/lazy-pane.tsx";

export const LazySidebarSettings = lazyPane(
  () => import("./sidebar-settings.tsx"),
  (module) => module.SidebarSettings,
);

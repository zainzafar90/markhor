import { lazyPane } from "../ui/lazy-pane.tsx";

export const LazyRewindDialog = lazyPane(
  () => import("./rewind-dialog.tsx"),
  (module) => module.RewindDialog,
);

import { lazyPane } from "../ui/lazy-pane.tsx";
export const LazyLightbox = lazyPane(
  () => import("./lightbox.tsx"),
  (module) => module.Lightbox,
);

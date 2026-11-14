import { lazy } from "react";

export const LazyLightbox = lazy(() =>
  import("./lightbox.tsx").then((module) => ({ default: module.Lightbox })),
);

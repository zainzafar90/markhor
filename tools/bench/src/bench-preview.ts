import { serverGroup } from "./bench-composer.ts";
import { previewGates, previewNotes } from "./bench-gates-preview.ts";
import { previewSizes } from "./bench-sizes-preview.ts";
import { measureHost } from "./scenario-preview-host.ts";
import { measureLoad } from "./scenario-preview-load.ts";
import { withPreviewWorld } from "./scenario-preview-setup.ts";

export const previewRun = serverGroup(
  "S40 preview",
  ({ artifacts, quick }) => {
    const sizes = previewSizes(quick);

    return withPreviewWorld(artifacts, async (world) => ({
      load: await measureLoad(world, sizes),
      host: await measureHost(world, sizes),
    }));
  },
  previewGates,
  previewNotes,
);

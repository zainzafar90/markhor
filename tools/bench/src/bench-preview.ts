import { runOf, type Run } from "./bench-composer.ts";
import { sameForEveryEngine, type PerEngine } from "./bench-engine.ts";
import { previewGates, previewNotes } from "./bench-gates-preview.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { previewSizes } from "./bench-sizes-preview.ts";
import { measureHost } from "./scenario-preview-host.ts";
import { measureLoad } from "./scenario-preview-load.ts";
import { withPreviewWorld } from "./scenario-preview-setup.ts";

/* S40 talks to the server only, so one run stands for every engine */
export async function previewRun({
  lanes,
  artifacts,
  quick,
}: GroupContext): Promise<PerEngine<Run>> {
  console.log("bench: S40 preview");

  const sizes = previewSizes(quick);
  const measured = await withPreviewWorld(artifacts, async (world) => ({
    load: await measureLoad(world, sizes),
    host: await measureHost(world, sizes),
  }));

  return sameForEveryEngine(lanes, runOf(previewGates(measured), previewNotes(measured), measured));
}

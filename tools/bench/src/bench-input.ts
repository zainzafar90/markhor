import type { Run } from "./bench-composer.ts";
import { eachEngine, type PerEngine } from "./bench-engine.ts";
import { inputGates, inputNotes, type InputResults } from "./bench-gates-input.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { withServer } from "./bench-server.ts";
import { runAttachments } from "./scenario-attachments.ts";
import { runSteer } from "./scenario-steer.ts";
import { runUploadApi } from "./scenario-upload-api.ts";

/* S9 steer and S10a–d; a fresh rate-limit bucket each */
export function inputRun({ lanes, artifacts }: GroupContext): Promise<PerEngine<Run>> {
  return eachEngine(lanes, async (browser) => {
    console.log("bench: S9 steer");
    const steer = await withServer(artifacts, (server) => runSteer(browser, server));

    console.log("bench: S10a-c attachments in the web app");
    const attachments = await withServer(artifacts, (server) => runAttachments(browser, server));

    console.log("bench: S10c-d uploads and sends from node");
    const uploads = await withServer(artifacts, runUploadApi);

    const results: InputResults = { steer, attachments, uploads };

    return { gates: inputGates(results), own: [], notes: inputNotes(results), results };
  });
}

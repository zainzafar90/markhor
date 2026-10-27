import { readChunkSizes } from "./bench-chunk-read.ts";
import { runOf, type Run } from "./bench-composer.ts";
import { eachEngine, type PerEngine } from "./bench-engine.ts";
import { VOICE_MARKERS, voiceGates, voiceNotes } from "./bench-gates-voice.ts";
import { readIsolation } from "./bench-lazy-isolation.ts";
import { voiceModeGates, voiceModeNotes } from "./bench-gates-voice-mode.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { runVoice } from "./scenario-voice.ts";
import { runVoiceDerive } from "./scenario-voice-derive.ts";
import { runVoiceMode } from "./scenario-voice-mode.ts";

const READS_FULL = 30;
const READS_QUICK = 10;
const LOOPS_FULL = 8;
const LOOPS_QUICK = 3;

/* derive and sizes run once */
export async function voiceRun({
  lanes,
  artifacts,
  live,
  quick,
}: GroupContext): Promise<PerEngine<Run>> {
  console.log("bench: S44 voice, read aloud and voice mode with a fake app mic and voice");

  const derive = runVoiceDerive();
  const chunks = await readChunkSizes("voice", artifacts.webDir);
  const isolation = await readIsolation("voice", artifacts.webDir, VOICE_MARKERS);
  const outcomes = await eachEngine(lanes, async (browser) => ({
    read: await runVoice(browser, live, quick ? READS_QUICK : READS_FULL),
    mode: await runVoiceMode(browser, live, quick ? LOOPS_QUICK : LOOPS_FULL),
  }));
  const runs: PerEngine<Run> = new Map();

  for (const [engine, outcome] of outcomes) {
    if (!outcome.ok) {
      runs.set(engine, outcome);
      continue;
    }

    const { read, mode } = outcome.value;
    const measured = { ...read, derive, chunks, isolation };

    runs.set(engine, {
      ok: true,
      value: runOf(
        [...voiceGates(measured), ...voiceModeGates(mode)],
        [...voiceNotes(measured), ...voiceModeNotes(mode)],
        { ...measured, mode },
      ),
    });
  }

  return runs;
}

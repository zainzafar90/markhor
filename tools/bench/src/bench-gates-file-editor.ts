import { within, type Gate } from "./bench-gate-builders.ts";
import { p50And95, type Note } from "./bench-notes.ts";
import type { FileEditorResult } from "./scenario-file-editor.ts";

const OPEN_MS = 300;
const KEY_MS = 16;
const SAVE_SERVER_MS = 150;
const SAVE_SHOWN_MS = 300;

export type TornResult = { tries: number; torn: number; passed: boolean };

function zeroGate(name: string, value: number, target = "0"): Gate {
  return {
    scenario: "S32",
    name,
    target,
    measured: String(value),
    value,
    kind: "plain",
    pass: value === 0,
  };
}

export function fileEditorGates(result: FileEditorResult, torn: TornResult): Gate[] {
  return [
    zeroGate("Editor code fetched before the first Edit (bytes)", result.codeBeforeEdit),
    within("S32", "Edit → editor painted p95, code fetched first", result.openMs, OPEN_MS),
    within("S32", "Keypress → painted p95, 1 MiB file", result.keyBigMs, KEY_MS),
    within("S32", "Keypress → painted p95, 50 KiB with colours", result.keyRichMs, KEY_MS),
    within("S32", "Save request p95, 100 KiB file", result.saveServerMs, SAVE_SERVER_MS),
    within("S32", "Save → Saved shown p95, 100 KiB file", result.saveShownMs, SAVE_SHOWN_MS),
    zeroGate(`Races the save did not refuse, of ${result.raced}`, result.raced - result.conflicts),
    zeroGate(
      `Races that lost the other writer's text, of ${result.raced}`,
      result.raced - result.kept,
    ),
    zeroGate(
      `Torn files or lost mode bits after kill -9, of ${torn.tries}`,
      torn.passed ? 0 : Math.max(1, torn.torn),
    ),
    zeroGate("File calls in 3 s with the editor open and idle", result.idleCalls),
    zeroGate("Editor timers started in 3 s idle", result.idleTimers),
  ];
}

export function fileEditorNotes(result: FileEditorResult, torn: TornResult): Note[] {
  return [
    { scenario: "S32", name: "Edit open p50 / p95", value: p50And95(result.openMs) },
    { scenario: "S32", name: "Keypress 1 MiB p50 / p95", value: p50And95(result.keyBigMs) },
    { scenario: "S32", name: "Keypress 50 KiB p50 / p95", value: p50And95(result.keyRichMs) },
    { scenario: "S32", name: "Save request p50 / p95", value: p50And95(result.saveServerMs) },
    {
      scenario: "S32",
      name: "Editor code after the first Edit",
      value: `${(result.codeAfterEdit / 1024).toFixed(1)} KiB`,
    },
    {
      scenario: "S32",
      name: "Method",
      value:
        `keypress: keydown to the painted frame, vsync included; the save request is the browser's own request-to-response time over loopback, not a LAN. ` +
        `The crash loop kills a child process that saves in a tight loop, ${torn.tries} times, and checks the file is whole each time. iPhone WebKit typing was not measured`,
    },
  ];
}

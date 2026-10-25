import { ms, type Gate } from "./bench-gate-builders.ts";
import type { CrashReopen } from "./scenario-engine-crash.ts";
import type { FeatureCheck, MixedPair } from "./scenario-engine-checks.ts";

/* the S6 with-snapshot target */
const REOPEN_MS = 400;

export type EngineChecks = { features: FeatureCheck; crash: CrashReopen; mixed: MixedPair | null };

/* B8: one-time WebKit checks, WebKit rows only */
export function engineCheckGates({ features, crash, mixed }: EngineChecks): Gate[] {
  const gates: Gate[] = [
    {
      scenario: "B8",
      name: "Platform features: color-mix, :has(), dvh, module worker, IndexedDB, ResizeObserver",
      target: "all present",
      measured:
        features.missing.length === 0
          ? `${features.checked} of ${features.checked}`
          : `missing ${features.missing.join(", ")}`,
      value: features.missing.length,
      kind: "check",
      pass: features.missing.length === 0,
    },
    {
      scenario: "B8",
      name: "WebContent killed mid-stream: the reopen paints and reconnects",
      target: `≤ ${REOPEN_MS} ms, connected`,
      measured: `${ms(crash.ms)} (${crash.phase}), ${crash.reconnectError === null ? "connected" : `not connected: ${crash.reconnectError}`}`,
      value: crash.ms,
      kind: "check",
      pass: crash.ms <= REOPEN_MS && crash.reconnectError === null,
    },
  ];

  if (mixed === null) {
    return gates;
  }

  return [
    ...gates,
    {
      scenario: "B8",
      name: "Chrome A and WebKit B on one chat: both paint the stream, same text",
      target: "both paint, same text",
      measured: `${mixed.chromePaints} / ${mixed.webkitPaints} paints, ${mixed.textError === null ? "same text" : `different text: ${mixed.textError}`}`,
      value: mixed.webkitPaints,
      kind: "check",
      pass: mixed.chromePaints > 0 && mixed.webkitPaints > 0 && mixed.textError === null,
    },
  ];
}

import type { Harness } from "../contract/harness-contract.ts";
import type { AgentLimits } from "../contract/usage-limits-contract.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { agentLimitsView, type WindowView } from "../usage/usage-limit-model.ts";

type Spender = { harness: Harness };

type OpenWindow = WindowView & { reset: { kind: "ahead"; iso: string; text: string } };

export function runAtOnceText(count: number): string {
  return `${count} agents will run at once`;
}

function isOpen(window: WindowView): window is OpenWindow {
  return window.reset.kind === "ahead" && window.percent !== null;
}

function clock(iso: string, zone: string | undefined): string {
  return new Intl.DateTimeFormat("en-GB", {
    hour: "2-digit",
    minute: "2-digit",
    hour12: false,
    timeZone: zone,
  }).format(new Date(iso));
}

function fullest(windows: readonly OpenWindow[]): OpenWindow | null {
  return windows.reduce<OpenWindow | null>(
    (best, each) => ((best?.percent ?? -1) >= (each.percent ?? 0) ? best : each),
    null,
  );
}

function readingOf(limits: AgentLimits | undefined, now: number): OpenWindow | null {
  const view = limits === undefined ? null : agentLimitsView(limits, now);

  return view?.kind === "observed" ? fullest(view.windows.filter(isOpen)) : null;
}

export function spendLines(
  targets: readonly Spender[],
  limits: readonly AgentLimits[],
  now: number,
  zone?: string,
): string[] {
  const harnesses = [...new Set(targets.map((target) => target.harness))];

  return harnesses.map((harness) => {
    const name = HARNESS_LABEL[harness];
    const open = readingOf(
      limits.find((each) => each.harness === harness),
      now,
    );
    const shared = targets.filter((target) => target.harness === harness).length;

    if (open === null) {
      return `${name}: no limit reading yet`;
    }

    const line = `${name} ${open.percent}% · resets ${clock(open.reset.iso, zone)}`;

    return shared > 1 ? `${line} (shared by ${shared})` : line;
  });
}

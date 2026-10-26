import { serverGroup } from "./bench-composer.ts";
import { fanOutGates, fanOutNotes } from "./bench-gates-fan-out.ts";
import { runFanOut } from "./scenario-fan-out.ts";

export const fanOutRun = serverGroup(
  "S43 multi-model send",
  ({ artifacts }) => runFanOut(artifacts),
  fanOutGates,
  fanOutNotes,
);

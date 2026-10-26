import { serverGroup } from "./bench-composer.ts";
import { acpGates, acpNotes } from "./bench-gates-acp.ts";
import { runAcp } from "./scenario-acp.ts";

export const acpRun = serverGroup(
  "S53 ACP agents",
  ({ artifacts }) => runAcp(artifacts),
  acpGates,
  acpNotes,
);

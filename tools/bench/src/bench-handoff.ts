import { serverGroup } from "./bench-composer.ts";
import { handoffGates, handoffNotes } from "./bench-gates-handoff.ts";
import { HANDOFF_FULL, HANDOFF_QUICK } from "./bench-sizes-handoff.ts";
import { runHandoff } from "./scenario-handoff.ts";

/* needs no browser; engines share numbers */
export const handoffRun = serverGroup(
  "S50 continue in another agent",
  ({ artifacts, quick }) => runHandoff(artifacts, quick ? HANDOFF_QUICK : HANDOFF_FULL),
  handoffGates,
  handoffNotes,
);

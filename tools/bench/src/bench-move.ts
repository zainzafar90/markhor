import { serverGroup } from "./bench-composer.ts";
import { moveGates, moveNotes } from "./bench-gates-move.ts";
import { MOVE_FULL, MOVE_QUICK } from "./bench-sizes-move.ts";
import { runMove } from "./scenario-move.ts";

/* needs no browser; engines share numbers */
export const moveRun = serverGroup(
  "S51 move a chat between machines",
  ({ artifacts, quick }) => runMove(artifacts, quick ? MOVE_QUICK : MOVE_FULL),
  moveGates,
  moveNotes,
);

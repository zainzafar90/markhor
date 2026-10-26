import { serverGroup } from "./bench-composer.ts";
import { shareGates, shareNotes } from "./bench-gates-share.ts";
import { runShare } from "./scenario-share.ts";

/* S55 needs no browser; both engines read the same server numbers */
export const shareRun = serverGroup(
  "S55 sharing, export",
  ({ artifacts, sizes }) => runShare(artifacts, sizes.share),
  shareGates,
  shareNotes,
);

import { serverGroup } from "./bench-composer.ts";
import { shareGates, shareNotes } from "./bench-gates-share.ts";
import { runShare } from "./scenario-share.ts";

/* needs no browser; engines share numbers */
export const shareRun = serverGroup(
  "S55 sharing, export",
  ({ artifacts, sizes }) => runShare(artifacts, sizes.share),
  shareGates,
  shareNotes,
);

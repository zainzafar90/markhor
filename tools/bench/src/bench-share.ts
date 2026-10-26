import { serverGroup } from "./bench-composer.ts";
import { shareGates, shareNotes } from "./bench-gates-share.ts";
import { SHARE_FULL, SHARE_QUICK } from "./bench-sizes-share.ts";
import { runShare } from "./scenario-share.ts";

/* needs no browser; engines share numbers */
export const shareRun = serverGroup(
  "S55 sharing, export",
  ({ artifacts, quick }) => runShare(artifacts, quick ? SHARE_QUICK : SHARE_FULL),
  shareGates,
  shareNotes,
);

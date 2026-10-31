import type { ApiResult } from "../../api/markhor-api.ts";
import type { GitActionReply } from "../../contract/git/git-action-contract.ts";
import { rejection } from "../mock-reply.ts";
import { progress, reply, type Scene } from "./mock-git-scene.ts";
import { dirtyCount, setDirty } from "./mock-git-status.ts";
import { shortChatId } from "./mock-worktrees.ts";

/* the default branch asks first unless the user answered */
export function commitOrPush(
  scene: Scene,
  kind: "commit" | "push",
  answer: { confirmed: boolean; branchOff: boolean },
): ApiResult<GitActionReply> {
  const { journal, id, extra, worktree, target } = scene;
  const dirty = dirtyCount(journal, target, extra);

  if (kind === "commit" && dirty === 0) {
    return reply(scene, "commit", false, { branch: scene.branch });
  }

  const onDefault = worktree === null && scene.branch === target.project.branch;

  if (onDefault && !answer.confirmed && !answer.branchOff) {
    const question = `${scene.branch} is the default branch. Do this on ${scene.branch} anyway?`;

    return rejection(journal, "confirm_required", question);
  }

  const at = answer.branchOff ? `markhor/${shortChatId(id)}` : scene.branch;

  if (answer.branchOff) {
    extra.current = at;
    progress(scene, kind, "branch");
  }

  if (kind === "commit") {
    progress(scene, "commit", "commit");
    setDirty(journal, target, extra, 0);
    extra.unpushed += 1;

    if (worktree) {
      worktree.unpushed = (worktree.unpushed ?? 0) + 1;
    }

    return reply(scene, "commit", true, { branch: at, commit: "a".repeat(40) });
  }

  if (extra.behind > 0) {
    return rejection(journal, "behind_upstream", "pull or rebase first");
  }

  const nothing = extra.pushed && (worktree?.unpushed ?? extra.unpushed) === 0;

  if (!nothing) {
    progress(scene, "push", "push");
  }

  extra.pushed = true;
  extra.unpushed = 0;

  if (worktree) {
    worktree.unpushed = 0;
  }

  return reply(scene, "push", !nothing, { branch: at });
}

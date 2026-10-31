import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const files = [
  "apps/web/src/contract/conversation/chat-group-request-contract.ts",
  "apps/web/src/contract/conversation/conversation-contract.ts",
  "apps/web/src/contract/conversation/conversation-created-contract.ts",
  "apps/web/src/contract/git/worktree-base-contract.ts",
  "apps/web/src/contract/git/worktree-cleanup-contract.ts",
  "apps/web/src/contract/git/worktree-contract.ts",
  "apps/web/src/contract/git/worktree-edit-contract.ts",
  "apps/web/src/contract/git/worktree-settings-contract.ts",
  "crates/contract/src/chat-group.rs",
  "crates/contract/src/worktree-base.rs",
  "crates/contract/src/worktree-cleanup.rs",
  "crates/contract/src/worktree-edit.rs",
  "crates/contract/src/worktree-reuse.rs",
  "crates/contract/src/worktree-settings.rs",
  "crates/contract/src/worktree-setup.rs",
  "crates/contract/src/worktree.rs",
  "crates/contract/src/write.rs",
  "crates/server/src/conversation/conversation-project-insert.rs",
  "crates/server/src/files/folder-file-pinned-command.rs",
  "crates/server/src/http/git/worktree-config-routes.rs",
  "crates/server/src/http/git/worktree-edit-routes.rs",
  "crates/server/src/http/git/worktree-reply.rs",
  "crates/server/src/import/import-replay.rs",
  "crates/server/src/scripts/script-start-manual.rs",
  "crates/server/src/store/store-schema-worktree-settings.rs",
  "crates/server/src/terminal/terminal-registry-live.rs",
  "crates/server/src/worktree/create/worktree-add.rs",
  "crates/server/src/worktree/create/worktree-base-list.rs",
  "crates/server/src/worktree/create/worktree-base.rs",
  "crates/server/src/worktree/create/worktree-branch-name.rs",
  "crates/server/src/worktree/cleanup/worktree-cleanup-run.rs",
  "crates/server/src/worktree/cleanup/worktree-cleanup.rs",
  "crates/server/src/worktree/registry/worktree-config-set.rs",
  "crates/server/src/worktree/registry/worktree-config.rs",
  "crates/server/src/worktree/create/worktree-create.rs",
  "crates/server/src/worktree/registry/worktree-ctx.rs",
  "crates/server/src/worktree/create/worktree-env-copy.rs",
  "crates/server/src/worktree/create/worktree-env-write.rs",
  "crates/server/src/worktree/admission/worktree-folder.rs",
  "crates/server/src/worktree/cleanup/worktree-force.rs",
  "crates/server/src/worktree/admission/worktree-guards.rs",
  "crates/server/src/worktree/cleanup/worktree-merged.rs",
  "crates/server/src/worktree/move/worktree-move-admission.rs",
  "crates/server/src/worktree/move/worktree-move-local.rs",
  "crates/server/src/worktree/move/worktree-move-new.rs",
  "crates/server/src/worktree/registry/worktree-patch.rs",
  "crates/server/src/worktree/create/worktree-pr-base.rs",
  "crates/server/src/worktree/registry/worktree-reconcile.rs",
  "crates/server/src/worktree/cleanup/worktree-remove.rs",
  "crates/server/src/worktree/registry/worktree-rename.rs",
  "crates/server/src/worktree/create/worktree-replace.rs",
  "crates/server/src/worktree/create/worktree-reuse.rs",
  "crates/server/src/worktree/admission/worktree-root.rs",
  "crates/server/src/worktree/create/worktree-setup-run.rs",
  "crates/server/src/worktree/create/worktree-setup-steps.rs",
  "crates/server/src/worktree/cleanup/worktree-size.rs",
  "crates/server/src/worktree/cleanup/worktree-stale.rs",
  "crates/server/src/worktree/registry/worktree-status.rs",
  "crates/server/src/worktree/registry/worktree-walk.rs",
  "crates/server/tests/support/test-schema-undo-worktree-settings.rs",
  "crates/server/tests/worktree-base-pick.rs",
  "crates/server/tests/worktree-cleanup-rules.rs",
];

const inherited = new Set([
  '"Codex", or "Claude #2" when two targets match',
  "absent: the Default account",
  "branch: an in-folder chat's PR branch, no folder",
  "failed only; a retry with the same ids starts it",
  "false: an earlier attempt made the folder and this call only reused it",
  "git counts are null when git could not tell",
  "ids are the client's; a retry with them replays",
  "in_folder: one folder, so every target must be in ask mode",
  "keys: the fields sharing the object with the outcome",
  "open groups only: not kept, two or more members shown",
  "seq of the last finished or needs-you output; 0: none",
  "set while moving, once moved away, and on a chat that arrived by a move",
  "targets[0] is the open, empty chat; its files are shared",
  "the chat whose agent started this one; absent: a person did",
  "worktrees stay for the safe cleanup; none is removed",
]);

test("added worktree comments stay lowercase and within eight words", async () => {
  const violations: string[] = [];

  for (const path of files) {
    const source = await readFile(new URL(`../../../../${path}`, import.meta.url), "utf8");

    for (const comment of source.matchAll(/\/\*([\s\S]*?)\*\//g)) {
      const body = comment[1]?.trim();

      assert.ok(body);

      if (inherited.has(body)) {
        continue;
      }

      if (body.split(/\s+/).length > 8 || body !== body.toLowerCase()) {
        violations.push(`${path}: ${body}`);
      }
    }
  }

  assert.deepEqual(violations, []);
});

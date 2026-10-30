import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";

const run = promisify(execFile);
const policies = [
  ["queued sends and destructive folder admission", "dispatch/folder-send-policy.rs"],
  ["cwd validation preserves transaction replay", "conversation/conversation-admission-path.rs"],
];

for (const [name, path] of policies) {
  test(`server pure policy: ${name}`, async () => {
    const temporary = await mkdtemp(join(tmpdir(), "markhor-server-policy-"));

    try {
      const source = fileURLToPath(
        new URL(`../../../../crates/server/src/${path}`, import.meta.url),
      );
      const binary = join(temporary, "policy-tests");

      await run("rustc", ["--edition=2024", "--test", source, "-o", binary], { timeout: 10_000 });

      const result = await run(binary, [], { timeout: 10_000 });

      assert.match(result.stdout, /test result: ok/);
    } finally {
      await rm(temporary, { recursive: true, force: true });
    }
  });
}

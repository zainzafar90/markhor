/* ported from T3 Code (MIT): packages/client-runtime/src/work-log/commandLabel.test.ts */
import assert from "node:assert/strict";
import { test } from "node:test";

import { commandLabel } from "./command-label.ts";

test("a login shell wrapper shows the command inside", () => {
  assert.equal(commandLabel('/bin/bash -lc "pnpm test"'), "pnpm test");
  assert.equal(commandLabel("/bin/zsh -lc 'git status -s'"), "git status -s");
  assert.equal(commandLabel("bash -c ls"), "ls");
});

test("escaped quotes inside the wrapper are restored", () => {
  assert.equal(commandLabel('/bin/bash -lc "echo \\"hi\\""'), 'echo "hi"');
});

test("a plain command passes through", () => {
  assert.equal(commandLabel("pnpm test"), "pnpm test");
  assert.equal(commandLabel("bashful --help"), "bashful --help");
  assert.equal(commandLabel("sh"), "sh");
});

test("shell options before -c are skipped", () => {
  assert.equal(commandLabel("/bin/bash --rcfile /tmp/config -c 'git status'"), "git status");
  assert.equal(
    commandLabel('"C:\\Program Files\\Git\\bin\\bash.exe" -lc "git status"'),
    "git status",
  );
});

test("a shell that runs a script file is not unwrapped", () => {
  assert.equal(commandLabel("zsh script.sh -c 'git status'"), "zsh script.sh -c 'git status'");
  assert.equal(commandLabel("zsh -lc 'git status"), "zsh -lc 'git status");
  assert.equal(commandLabel("zsh -lc"), "zsh -lc");
});

test("env and sudo wrappers with their options are removed", () => {
  assert.equal(commandLabel("zsh -lc 'CI=1 env -u DEBUG sudo -u root vp test run'"), "vp test run");
  assert.equal(commandLabel("sudo -u root pnpm test"), "pnpm test");
  assert.equal(commandLabel("PATH+=:/tools npm test"), "npm test");
});

test("a command that is only a wrapper keeps its text", () => {
  assert.equal(commandLabel("zsh -lc 'env'"), "env");
  assert.equal(commandLabel("sudo"), "sudo");
});

test("leading cd and setup commands are dropped", () => {
  assert.equal(commandLabel("cd packages/client-runtime && vp test run"), "vp test run");
  assert.equal(commandLabel("cd $(find . -type d | head -1) && git status"), "git status");
  assert.equal(commandLabel("cd /tmp && # use the workspace\nnpm test"), "npm test");
  assert.equal(commandLabel("cd ${ROOT:-path;with;semicolons} && bun test"), "bun test");
  assert.equal(commandLabel("source ~/.nvm/nvm.sh && nvm use"), "nvm use");
  assert.equal(commandLabel("unset DEBUG; node app.js"), "node app.js");
  assert.equal(
    commandLabel("/bin/zsh -lc 'cd app && pnpm build && pnpm test'"),
    "pnpm build && pnpm test",
  );
});

test("a command with only setup keeps its text, and case matters", () => {
  assert.equal(commandLabel("export NODE_ENV=test"), "export NODE_ENV=test");
  assert.equal(commandLabel("cd /tmp"), "cd /tmp");
  assert.equal(commandLabel("CD /tmp && npm test"), "CD /tmp && npm test");
});

test("powershell wrappers show their script", () => {
  assert.equal(commandLabel('powershell.exe -NoProfile -Command "Get-Date"'), "Get-Date");
  assert.equal(commandLabel("pwsh -NoLogo -c git status"), "git status");
  assert.equal(
    commandLabel('powershell -NoProfile -Command "Set-Location C:\\repo; npm test"'),
    "npm test",
  );
  assert.equal(commandLabel("powershell -File run.ps1"), "powershell -File run.ps1");
});

test("leading comments are skipped", () => {
  assert.equal(commandLabel("# first\n  # second\ngit status"), "git status");
});

test("nested shells stop at a bounded depth", () => {
  let command = "git status";

  for (let depth = 0; depth < 9; depth += 1) {
    command = `sh -c '${command.replaceAll("'", "'\\''")}'`;
  }

  assert.equal(commandLabel(command).startsWith("sh -c"), true);
});

test("a long run of setup segments is bounded", () => {
  const setup = Array.from({ length: 2000 }, (_, index) => `export V${index}=1`);

  assert.equal(commandLabel([...setup, "npm test"].join(";")).startsWith("export V"), true);
});

test("a redacted command with intact quoting unwraps", () => {
  assert.equal(
    commandLabel(
      `/bin/zsh -lc 'curl -H "Authorization: Bearer [REDACTED_SECRET]" https://example.com'`,
    ),
    'curl -H "Authorization: Bearer [REDACTED_SECRET]" https://example.com',
  );
});

test("a wrapper broken by redaction keeps its text", () => {
  const input = `/bin/zsh -lc "python3 -c 'token=[REDACTED_SECRET]"apiToken\\"]; print(token)'"`;

  assert.equal(commandLabel(input), input);
});

test("control characters show as pictures", () => {
  assert.equal(commandLabel("printf '\u001b[31mred\u001b[0m'"), "printf '␛[31mred␛[0m'");
  assert.equal(commandLabel("printf 'a\\tb'\r\necho done"), "printf 'a\\tb'\r\necho done");
});

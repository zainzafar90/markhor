import assert from "node:assert/strict";
import { test } from "node:test";

import { fileItems } from "../files/file-items.ts";
import { scriptItems } from "../scripts/script-palette-items.ts";
import type { PaletteCommands, PaletteTarget } from "./palette-item.ts";
import { runTarget } from "./palette-run.ts";

function pick(target: PaletteTarget): string[][] {
  const calls: string[][] = [];
  const commands: PaletteCommands = {
    run: () => {},
    openChat: () => {},
    openChatBeside: () => {},
    openHit: () => {},
    newChatIn: () => {},
    openSetting: () => {},
    openFile: (...args) => {
      calls.push(args);
    },
    runScript: (...args) => {
      calls.push(args);
    },
  };

  if (target.kind === "submenu" || target.kind === "theme") {
    throw new Error("fixture requires an executable target");
  }

  runTarget(target, commands, "");
  return calls;
}

test("a file pick retains its owning server and chat instead of using the current selection", () => {
  const item = fileItems("paired", "same-chat-id", ["README.md"])[0];

  assert.ok(item);
  assert.deepEqual(pick(item.target), [["paired", "same-chat-id", "README.md"]]);
});

test("a script pick retains its owning server and chat instead of using the primary connection", () => {
  const item = scriptItems([{ name: "check", command: "echo local fake", timeout_secs: 30 }], {
    envKey: "paired",
    conversationId: "same-chat-id",
  })[0];

  assert.ok(item);
  assert.deepEqual(pick(item.target), [["paired", "same-chat-id", "check"]]);
});

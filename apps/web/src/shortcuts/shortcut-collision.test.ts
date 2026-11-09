import assert from "node:assert/strict";
import { test } from "node:test";

import { ACTIONS, defaultBindings, scopesOverlap, type ActionId } from "./shortcut-actions.ts";
import { checkCollision, type CollisionEnv, type Verdict } from "./shortcut-collision.ts";
import { parseCombo, type Platform } from "./shortcut-combo.ts";

function verdict(
  text: string,
  options: { as?: ActionId; platform?: Platform; app?: boolean } = {},
): Verdict {
  const platform = options.platform ?? "mac";
  const env: CollisionEnv = { platform, desktopApp: options.app ?? false };
  const parsed = parseCombo(text, platform);

  assert.ok(parsed.ok, `${text} should parse`);
  return checkCollision(
    parsed.combo,
    options.as ?? "dictation.hold",
    defaultBindings(platform),
    env,
  );
}

test("a key another Markhor action owns is refused and names that action", () => {
  assert.deepEqual(verdict("Mod+K"), {
    kind: "refused",
    reason: "⌘K is used by Command palette",
    by: "palette.open",
  });
});

test("the same combo written another way is still refused", () => {
  assert.equal(verdict("cmd-k").kind, "refused");
  assert.equal(verdict("Ctrl+K", { platform: "other" }).kind, "refused");
});

test("an action does not clash with its own current key", () => {
  assert.equal(verdict("Mod+K", { as: "palette.open" }).kind, "free");
});

test("Fn Fn and Command Space are refused as macOS keys", () => {
  const fn = verdict("Fn");
  const spotlight = verdict("Mod+Space");

  assert.equal(fn.kind, "refused");
  assert.match(fn.kind === "refused" ? fn.reason : "", /Dictation/);
  assert.equal(spotlight.kind, "refused");
});

test("fixed editing keys are refused with the reason", () => {
  for (const text of ["Mod+C", "Mod+V", "Mod+Z", "Mod+A", "Enter", "Tab", "Escape"]) {
    const result = verdict(text);

    assert.equal(result.kind, "refused", text);
    assert.match(result.kind === "refused" ? result.reason : "", /fixed|cannot be changed/i);
  }
});

test("Windows-key combos are refused off a Mac", () => {
  assert.equal(verdict("Meta+D", { platform: "other" }).kind, "refused");
  assert.equal(verdict("Alt+F4", { platform: "other" }).kind, "refused");
});

test("a browser key saves with a warning in a tab, and free in the desktop app", () => {
  const tab = verdict("Mod+T");

  assert.equal(tab.kind, "warn");
  assert.match(tab.kind === "warn" ? tab.reason : "", /browser may take this first/i);
  assert.equal(verdict("Mod+T", { app: true }).kind, "free");
});

test("Command W is a fixed app key in the desktop app and a browser key in a tab", () => {
  assert.equal(verdict("Mod+W", { app: true }).kind, "refused");
  assert.equal(verdict("Mod+W").kind, "warn");
});

test("a combo with no Command, Control or Alt is refused unless it is F1 to F19", () => {
  assert.equal(verdict("D").kind, "refused");
  assert.equal(verdict("Shift+D").kind, "refused");
  assert.equal(verdict("F13").kind, "free");
});

test("every default is valid text, so none falls back to Unassigned by accident", () => {
  for (const platform of ["mac", "other"] as const) {
    for (const action of ACTIONS) {
      assert.ok(defaultBindings(platform).get(action.id), `${action.id} default does not parse`);
    }
  }
});

test("scopes clash only when they overlap", () => {
  assert.equal(scopesOverlap("composer", "editor"), false);
  assert.equal(scopesOverlap("composer", "composer"), true);
  assert.equal(scopesOverlap("global", "editor"), true);
});

test("Mod+S belongs to the composer stash, so another composer action cannot take it", () => {
  assert.equal(verdict("Mod+S").kind, "refused");
});

test("no two default bindings share a key in overlapping scopes", () => {
  for (const platform of ["mac", "other"] as const) {
    const bindings = defaultBindings(platform);

    for (const first of ACTIONS) {
      const combo = bindings.get(first.id);

      if (!combo) {
        continue;
      }

      const result = checkCollision(combo, first.id, bindings, { platform, desktopApp: true });

      assert.notEqual(
        result.kind,
        "refused",
        `${first.id} on ${platform}: ${JSON.stringify(result)}`,
      );
    }
  }
});

test("the default dictation key is free everywhere, desktop app or tab", () => {
  for (const platform of ["mac", "other"] as const) {
    for (const app of [true, false]) {
      const combo = defaultBindings(platform).get("dictation.hold");

      assert.ok(combo);
      assert.deepEqual(
        checkCollision(combo, "dictation.hold", defaultBindings(platform), {
          platform,
          desktopApp: app,
        }),
        { kind: "free" },
        `${platform} app=${app}`,
      );
    }
  }
});

test("Mod+Enter is refused outside the composer because comment and edit boxes send with it", () => {
  assert.deepEqual(verdict("Mod+Enter", { as: "chat.new" }), {
    kind: "refused",
    reason: "⌘↵ sends in comment and edit boxes",
  });
  assert.equal(verdict("Ctrl+Enter", { as: "voice.mode", platform: "other" }).kind, "refused");
});

test("the composer's own flip action may keep Mod+Enter", () => {
  assert.equal(verdict("Mod+Enter", { as: "composer.flip" }).kind, "free");
});

test("global shortcuts cannot take Enter aliases used by fixed send boxes", () => {
  const modifiers = ["Ctrl", "Alt", "Shift", "Meta"];
  const platforms: Platform[] = ["mac", "other"];

  for (const platform of platforms) {
    for (let mask = 0; mask < 16; mask += 1) {
      const combo = [...modifiers.filter((_, index) => mask & (1 << index)), "Enter"].join("+");

      for (const action of ACTIONS.filter((item) => item.scope === "global")) {
        assert.equal(
          verdict(combo, { as: action.id, platform }).kind,
          "refused",
          `${platform} ${combo}`,
        );
      }
    }
  }
});

test("composer dictation may still use an otherwise free Enter alias", () => {
  assert.equal(verdict("Alt+Enter", { as: "dictation.hold", platform: "mac" }).kind, "free");
  assert.deepEqual(verdict("Ctrl+Enter", { as: "dictation.hold", platform: "mac" }), {
    kind: "refused",
    reason: "⌃↵ is used by Flip queue and steer",
    by: "composer.flip#2",
  });
});

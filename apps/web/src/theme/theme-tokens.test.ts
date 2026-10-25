import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { DARK_THEME, LIGHT_THEME } from "./theme-builtins.ts";
import { THEME_ROLES } from "./theme-roles.ts";

const STYLES = join(import.meta.dirname, "../styles");
const tokens = readFileSync(join(STYLES, "tokens.css"), "utf8");

function cssRoles(): Map<string, [string, string]> {
  const found = new Map<string, [string, string]>();

  for (const match of tokens.matchAll(/--([a-z0-9-]+): light-dark\(([^,]+), ([^)]+)\);/g)) {
    const [, role, light, dark] = match;

    if (role && light && dark) {
      found.set(role, [light, dark]);
    }
  }

  return found;
}

test("tokens.css defines every role with the built-in values", () => {
  const css = cssRoles();

  assert.deepEqual([...css.keys()], [...THEME_ROLES]);

  for (const role of THEME_ROLES) {
    assert.deepEqual(css.get(role), [LIGHT_THEME.colors[role], DARK_THEME.colors[role]], role);
  }
});

test("component CSS paints only through roles", () => {
  const raw = /#[0-9a-f]{3,8}\b|\brgba?\(|\bhsla?\(|\boklch\(|light-dark\(/i;
  const offenders = readdirSync(STYLES)
    .filter((file) => file.endsWith(".css") && file !== "tokens.css")
    .flatMap((file) =>
      readFileSync(join(STYLES, file), "utf8")
        .split("\n")
        .filter((line) => raw.test(line) && !line.includes("data:image"))
        .map((line) => `${file}: ${line.trim()}`),
    );

  assert.deepEqual(offenders, []);
});

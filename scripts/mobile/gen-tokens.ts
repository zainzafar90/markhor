import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { emitKotlin, emitSwift } from "./r4-token-emit.ts";
import { buildModel } from "./r4-token-model.ts";

const ROOT = new URL("../../", import.meta.url).pathname;
const SWIFT_PATH = `${ROOT}apps/ios/Markhor/Design/R4Tokens.swift`;
const KOTLIN_PATH = `${ROOT}apps/android/app/src/main/java/local/markhor/mobile/design/R4Tokens.kt`;

function readOrEmpty(path: string): string {
  try {
    return readFileSync(path, "utf8");
  } catch {
    return "";
  }
}

function main(): void {
  const check = process.argv.includes("--check");
  const model = buildModel();
  const outputs: readonly (readonly [string, string])[] = [
    [SWIFT_PATH, emitSwift(model)],
    [KOTLIN_PATH, emitKotlin(model)],
  ];
  const drifted = outputs.filter(([path, text]) => readOrEmpty(path) !== text);

  if (check) {
    if (drifted.length > 0) {
      console.error(`mobile tokens drifted: ${drifted.map(([path]) => path).join(", ")}`);
      console.error("run: node --experimental-strip-types scripts/mobile/gen-tokens.ts");
      process.exit(1);
    }

    return;
  }

  for (const [path, text] of drifted) {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, text);
  }
}

main();

import { isTestFile } from "./diff-test-file.ts";

export function visibleFiles<F extends { path: string }>(
  files: readonly F[],
  tests: "show" | "hide",
  target: string | undefined,
): readonly F[] {
  return tests === "hide"
    ? files.filter((file) => file.path === target || !isTestFile(file.path))
    : files;
}

/* tool paths are absolute; diff paths relative */
export function diffTargetIndex(
  files: readonly { path: string }[],
  target: string | undefined,
): number {
  if (target === undefined || target === "") {
    return -1;
  }

  return files.findIndex((file) => target === file.path || target.endsWith(`/${file.path}`));
}

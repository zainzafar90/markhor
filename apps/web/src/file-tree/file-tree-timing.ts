/* the bench reads this entry by name */
export const TREE_BUILD_MEASURE = "markhor:file-tree-build";

export function timedBuild<T>(run: () => T): T {
  const start = performance.now();
  const result = run();

  performance.clearMeasures(TREE_BUILD_MEASURE);
  performance.measure(TREE_BUILD_MEASURE, { start, end: performance.now() });

  return result;
}

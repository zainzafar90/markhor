export type CopyScope<N> = { contains(node: N | null): boolean };

/* the TeX to copy, or null to let the browser copy as usual */
export function copiedTex<N>(
  scope: CopyScope<N>,
  selection: { anchor: N | null; focus: N | null } | null,
  tex: string,
): string | null {
  if (selection === null || selection.anchor === null || selection.focus === null) {
    return null;
  }

  return scope.contains(selection.anchor) && scope.contains(selection.focus) ? tex : null;
}

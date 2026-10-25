type RenderScope = { zenroRenders?: Record<string, number> };

declare global {
  interface Window {
    /* installed by the bench probe; absent in normal use */
    zenroRenders?: Record<string, number>;
  }
}

export function countRender(name: string, scope: RenderScope = window): void {
  const counts = scope.zenroRenders;

  if (counts) {
    counts[name] = (counts[name] ?? 0) + 1;
  }
}

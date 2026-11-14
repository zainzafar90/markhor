import { use, useEffect } from "react";

import { FileLinksContext } from "../../file-links/file-links-context.ts";

const shown = new Set<string>();

function pathKey(scope: string, path: string): string {
  return `${scope}\n${path}`;
}

export function pathShown(scope: string, path: string): boolean {
  return shown.has(pathKey(scope, path));
}

/* thumbnail drew it; gallery may list it */
export function useMarkPathShown(path: string, ready: boolean): void {
  const scope = use(FileLinksContext)?.scope ?? "";

  useEffect(() => {
    if (ready) {
      shown.add(pathKey(scope, path));
    }
  }, [scope, path, ready]);
}

import { useState } from "react";

function sameSet(a: ReadonlySet<string>, b: ReadonlySet<string>): boolean {
  return a.size === b.size && [...a].every((value) => b.has(value));
}

/* same members, same object: memo'd rows keep skipping */
export function useStableSet(next: ReadonlySet<string>): ReadonlySet<string> {
  const [kept, setKept] = useState(next);

  if (sameSet(kept, next)) {
    return kept;
  }

  setKept(next);

  return next;
}

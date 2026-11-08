import { planInsert, type Anchor } from "./dictation-insert.ts";

export type MirrorParts = { before: string; ghost: string; after: string };

/* draft as the insert will leave it */
export function mirrorParts(
  anchor: Anchor | null,
  current: string,
  partial: string,
): MirrorParts | null {
  const ghost = partial.trim();

  if (anchor === null || ghost === "") {
    return null;
  }

  const plan = planInsert(anchor, current, ghost);

  if (plan === null) {
    return null;
  }

  return {
    before: plan.text.slice(0, plan.caret - ghost.length),
    ghost,
    after: plan.text.slice(plan.caret),
  };
}

import { foldComments, type ReplyComment } from "../reply-comments/reply-comment-format.ts";

const SETTLE_ATTEMPTS = 3;

/* carried: tray comment ids the steer holds */
type RestorePlan = { draft: string; carried: readonly string[] };

export type RestoreIo = {
  /* what the composer shows now, saved or not */
  visible(): string;
  /* the latest saved draft; throws when storage fails */
  readPersisted(): string;
  /* false when the saved draft is no longer expected; throws when storage fails */
  swapPersisted(expected: string, text: string): boolean;
  tray(): readonly ReplyComment[];
  removeComments(ids: readonly string[]): void;
  show(text: string): void;
};

/* the tray as the steer carried it */
function trayBlock(tray: readonly ReplyComment[]): string {
  return foldComments("x", tray).slice(1);
}

/* comments added after send stay out */
function carriedBy(tray: readonly ReplyComment[], steer: string): string[] {
  for (let count = tray.length; count > 0; count -= 1) {
    const sent = tray.slice(0, count);

    if (steer.endsWith(trayBlock(sent))) {
      return sent.map((comment) => comment.id);
    }
  }

  return [];
}

/* both texts survive; box may show unstored text */
export function reconcileDrafts(visible: string, saved: string): string {
  if (visible === saved || saved === "" || visible.includes(saved)) {
    return visible;
  }

  return visible === "" || saved.includes(visible) ? saved : `${saved}\n\n${visible}`;
}

/* null: the box already holds the steer's text */
export function planRestore(
  persisted: string,
  tray: readonly ReplyComment[],
  steer: string,
): RestorePlan | null {
  if (foldComments(persisted, tray) === steer || persisted.includes(steer)) {
    return null;
  }

  return {
    draft: persisted === "" ? steer : `${steer}\n\n${persisted}`,
    carried: carriedBy(tray, steer),
  };
}

/* true: saved; throws when it could not save */
export function restoreEarlierSteer(io: RestoreIo, steer: string): boolean {
  for (let attempt = 0; attempt < SETTLE_ATTEMPTS; attempt += 1) {
    const base = io.readPersisted();
    const plan = planRestore(reconcileDrafts(io.visible(), base), io.tray(), steer);

    if (plan === null) {
      return false;
    }

    /* another tab saved since the read: plan again */
    if (io.swapPersisted(base, plan.draft)) {
      finishRestore(io, plan);

      return true;
    }
  }

  throw new Error("the draft kept changing in another tab");
}

function finishRestore(io: RestoreIo, plan: RestorePlan): void {
  if (io.readPersisted() !== plan.draft) {
    throw new Error("the draft was not saved");
  }

  io.show(plan.draft);

  if (plan.carried.length > 0) {
    io.removeComments(plan.carried);
  }
}

import { foldComments, type ReplyComment } from "../reply-comments/reply-comment-format.ts";

/* carried: ids of the tray comments the steer already holds */
export type RestorePlan = { draft: string; carried: readonly string[] };

export type RestoreIo = {
  /* what the composer shows now, saved or not */
  visible(): string;
  /* the latest saved draft; throws when storage fails */
  readPersisted(): string;
  /* throws when storage fails */
  writePersisted(text: string): void;
  tray(): readonly ReplyComment[];
  removeComments(ids: readonly string[]): void;
  show(text: string): void;
};

/* the tray as the steer carried it */
function trayBlock(tray: readonly ReplyComment[]): string {
  return foldComments("x", tray).slice(1);
}

/* comments added after the send stay out: the steer holds a leading run */
function carriedBy(tray: readonly ReplyComment[], steer: string): string[] {
  for (let count = tray.length; count > 0; count -= 1) {
    const sent = tray.slice(0, count);

    if (steer.endsWith(trayBlock(sent))) {
      return sent.map((comment) => comment.id);
    }
  }

  return [];
}

/* both texts survive: the box can show text that never reached storage */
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

/* true: put back and saved; throws when it could not be saved */
export function restoreEarlierSteer(io: RestoreIo, steer: string): boolean {
  const plan = planRestore(reconcileDrafts(io.visible(), io.readPersisted()), io.tray(), steer);

  if (plan === null) {
    return false;
  }

  io.writePersisted(plan.draft);

  if (io.readPersisted() !== plan.draft) {
    throw new Error("the draft was not saved");
  }

  io.show(plan.draft);

  if (plan.carried.length > 0) {
    io.removeComments(plan.carried);
  }

  return true;
}

import { foldComments, type ReplyComment } from "../reply-comments/reply-comment-format.ts";

export type RestorePlan = { draft: string; clearTray: boolean };

export type RestoreIo = {
  /* what the composer shows now, saved or not */
  visible(): string;
  /* the latest saved draft; throws when storage fails */
  readPersisted(): string;
  /* throws when storage fails */
  writePersisted(text: string): void;
  tray(): readonly ReplyComment[];
  clearTray(): void;
  show(text: string): void;
};

/* the tray as the steer carried it */
function trayBlock(tray: readonly ReplyComment[]): string {
  return foldComments("x", tray).slice(1);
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

  const carried = tray.length > 0 && steer.endsWith(trayBlock(tray));

  return {
    draft: persisted === "" ? steer : `${steer}\n\n${persisted}`,
    clearTray: carried,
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

  if (plan.clearTray) {
    io.clearTray();
  }

  return true;
}

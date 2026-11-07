import type { PreviewSlot } from "../contract/workspace/preview-contract.ts";

export function reusableSlot(
  held: PreviewSlot | null,
  port: number,
  fresh: boolean,
): PreviewSlot | null {
  if (fresh || held === null || held.upstream_port !== port || held.state === "stopped") {
    return null;
  }

  return held;
}

/* tickets work once; reuse slot only */
export async function openReusing<View extends { kind: string }>(deps: {
  held: PreviewSlot | null;
  port: number;
  fresh: boolean;
  signIn(slot: PreviewSlot): Promise<View>;
  openFresh(): Promise<View>;
}): Promise<View> {
  const slot = reusableSlot(deps.held, deps.port, deps.fresh);

  if (slot !== null) {
    const view = await deps.signIn(slot);

    if (view.kind === "open") {
      return view;
    }
  }

  return deps.openFresh();
}

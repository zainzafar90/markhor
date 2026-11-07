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

export function sameSlot(a: PreviewSlot, b: PreviewSlot): boolean {
  return (
    a.slot === b.slot && a.upstream_port === b.upstream_port && a.gateway_port === b.gateway_port
  );
}

/* slot numbers recycle; trust only the live list */
export async function confirmHeld(
  held: PreviewSlot | null,
  listSlots: () => Promise<PreviewSlot[] | null>,
): Promise<PreviewSlot | null> {
  if (held === null) {
    return null;
  }

  const live = (await listSlots())?.find((each) => sameSlot(each, held));

  return live !== undefined && live.state !== "stopped" ? live : null;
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

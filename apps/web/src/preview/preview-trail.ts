export type TrailStop = { port: number; path: string };

export type Trail = { stops: readonly TrailStop[]; at: number };

export const EMPTY_TRAIL: Trail = { stops: [], at: -1 };

function sameStop(left: TrailStop | undefined, right: TrailStop): boolean {
  return left?.port === right.port && left.path === right.path;
}

export function visitStop(trail: Trail, stop: TrailStop): Trail {
  if (sameStop(trail.stops[trail.at], stop)) {
    return trail;
  }

  return { stops: [...trail.stops.slice(0, trail.at + 1), stop], at: trail.at + 1 };
}

export function stepTrail(trail: Trail, by: -1 | 1): Trail | null {
  const at = trail.at + by;

  return at >= 0 && at < trail.stops.length ? { stops: trail.stops, at } : null;
}

/* one live tile; `back` is where focus returns after it stops */
export type LiveState = { path: string | null; back: string | null };

export type LiveAction =
  | { kind: "play"; path: string }
  | { kind: "stop" }
  | { kind: "focused" }
  | { kind: "prune"; paths: ReadonlySet<string> };

export const IDLE: LiveState = { path: null, back: null };

export function liveReducer(state: LiveState, action: LiveAction): LiveState {
  if (action.kind === "play") {
    return state.path === action.path ? state : { path: action.path, back: null };
  }

  if (action.kind === "stop") {
    return state.path === null ? state : { path: null, back: state.path };
  }

  if (action.kind === "focused") {
    return state.back === null ? state : { ...state, back: null };
  }

  const gone = state.path !== null && !action.paths.has(state.path);

  return gone ? IDLE : state;
}

export type TileMode = "live" | "still" | "placeholder";

/* a live page always runs; others only inside the render set */
export function tileMode(state: LiveState, path: string, rendered: ReadonlySet<string>): TileMode {
  if (state.path === path) {
    return "live";
  }

  return rendered.has(path) ? "still" : "placeholder";
}

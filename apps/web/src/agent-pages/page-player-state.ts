export type Playing = {
  conversationId: string;
  path: string;
  name: string;
  title: string;
  shownBy: string | null;
  /* bumped to reload the open frame */
  reloads: number;
};

export type PlayRequest = Pick<Playing, "conversationId" | "path" | "name" | "title">;

export type PlayerAction =
  | { kind: "play"; request: PlayRequest }
  | { kind: "close" }
  | { kind: "reload" }
  | { kind: "retitle"; title: string }
  | { kind: "shown"; path: string; blockId: string };

export function playerReducer(state: Playing | null, action: PlayerAction): Playing | null {
  if (action.kind === "play") {
    const same =
      state?.path === action.request.path && state.conversationId === action.request.conversationId;

    return {
      ...action.request,
      shownBy: same ? state.shownBy : null,
      reloads: same ? state.reloads : 0,
    };
  }

  if (state === null || action.kind === "close") {
    return null;
  }

  if (action.kind === "reload") {
    return { ...state, reloads: state.reloads + 1 };
  }

  if (action.kind === "retitle") {
    return state.title === action.title ? state : { ...state, title: action.title };
  }

  return shownAgain(state, action.path, action.blockId);
}

/* newer card for same path reloads */
function shownAgain(state: Playing, path: string, blockId: string): Playing {
  if (state.path !== path || state.shownBy === blockId) {
    return state;
  }

  return {
    ...state,
    shownBy: blockId,
    reloads: state.shownBy === null ? state.reloads : state.reloads + 1,
  };
}

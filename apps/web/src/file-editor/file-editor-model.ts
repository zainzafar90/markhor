import type { FileWriter } from "../contract/workspace/folder-files-contract.ts";

export type SaveBase = { text: string; hash: string; writer?: FileWriter | null };

type EditorPhase =
  | { kind: "editing" }
  | { kind: "saving" }
  | { kind: "conflict" }
  | { kind: "failed"; message: string };

export type EditorState = {
  base: SaveBase;
  draft: string;
  phase: EditorPhase;
  /* newer version seen on disk */
  disk: SaveBase | null;
};

export type EditorAction =
  | { type: "typed"; text: string }
  | { type: "save_started" }
  | { type: "saved"; sent: string; hash: string }
  | { type: "conflict" }
  | { type: "failed"; message: string }
  | { type: "disk_seen"; disk: SaveBase }
  | { type: "reloaded"; base: SaveBase }
  | { type: "restored"; text: string; fileChanged: boolean };

export function startEditor(base: SaveBase, draft: string = base.text): EditorState {
  return { base, draft, phase: { kind: "editing" }, disk: null };
}

export function isDirty(state: EditorState): boolean {
  return state.draft !== state.base.text;
}

export function canSave(state: EditorState): boolean {
  return isDirty(state) && (state.phase.kind === "editing" || state.phase.kind === "failed");
}

function seen(state: EditorState, disk: SaveBase): EditorState {
  if (disk.hash === state.base.hash) {
    return state;
  }

  if (!isDirty(state) && state.phase.kind === "editing") {
    return startEditor(disk);
  }

  return { ...state, disk };
}

export function editorReducer(state: EditorState, action: EditorAction): EditorState {
  switch (action.type) {
    case "typed":
      return {
        ...state,
        draft: action.text,
        phase: state.phase.kind === "failed" ? { kind: "editing" } : state.phase,
      };
    case "save_started":
      return { ...state, phase: { kind: "saving" } };
    case "saved":
      return {
        ...state,
        base: { text: action.sent, hash: action.hash },
        phase: { kind: "editing" },
        disk: null,
      };
    case "conflict":
      return { ...state, phase: { kind: "conflict" } };
    case "failed":
      return { ...state, phase: { kind: "failed", message: action.message } };
    case "disk_seen":
      return seen(state, action.disk);
    case "reloaded":
      return startEditor(action.base);
    case "restored":
      return action.fileChanged
        ? { ...state, draft: action.text, phase: { kind: "conflict" }, disk: state.base }
        : { ...state, draft: action.text };
  }
}

export function overwriteWarning(writer: FileWriter | null | undefined): string {
  const head = "Replace the version on disk with yours?";

  if (writer?.kind === "device") {
    return `${head} What ${writer.name} saved is lost.`;
  }

  if (writer?.kind === "other") {
    return `${head} What the agent or another program wrote is lost.`;
  }

  return `${head} Whatever changed it is lost.`;
}

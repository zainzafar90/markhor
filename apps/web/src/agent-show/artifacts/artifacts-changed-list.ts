import type { DiffFile, DiffFileStatus } from "../../contract/git/git-contract.ts";
import type { Block } from "../../contract/run/block-contract.ts";
import { editPathsOf, toolFactsOf } from "../../contract/run/tool-facts-contract.ts";
import { isTurnPrompt } from "../../steer/steer-status.ts";
import { fileNameOf } from "../show-file-name.ts";
import { artifactsOf, folderOf, promptLine, type Artifact } from "./artifacts-list.ts";

export const CHANGED_CAP = 200;

/* null counts: binary, too large, or unknown */
export type Change = {
  path: string;
  status: DiffFileStatus;
  additions: number | null;
  deletions: number | null;
};

export type ShownArtifact = Artifact & { edited: boolean };

export type ChangedArtifact = {
  path: string;
  name: string;
  folder: string;
  created: boolean;
  additions: number | null;
  deletions: number | null;
  /* null when no edit step names the file */
  blockId: string | null;
  ordinal: number | null;
  from: string | null;
};

export type ArtifactList = {
  shown: ShownArtifact[];
  changed: ChangedArtifact[];
  /* distinct files listed */
  count: number;
  /* changed files past the cap */
  more: number;
};

type Touch = { path: string; blockId: string; ordinal: number; from: string | null };

/* counts only for a text patch */
export function changeOf(file: DiffFile): Change {
  const counted = file.patch.kind === "text";

  return {
    path: file.path,
    status: file.status,
    additions: counted ? file.additions : null,
    deletions: counted ? file.deletions : null,
  };
}

function touchesOf(blocks: readonly Block[]): Touch[] {
  const touches: Touch[] = [];
  let from: string | null = null;

  for (const block of blocks) {
    if (block.rewound !== undefined) {
      continue;
    }

    if (isTurnPrompt(block)) {
      from = promptLine(block.text);
    } else if (block.kind === "tool" && block.is_error !== true) {
      const facts = toolFactsOf(block);

      for (const path of facts.kind === "edit" ? editPathsOf(facts) : []) {
        touches.push({ path, blockId: block.block_id, ordinal: block.ordinal, from });
      }
    }
  }

  return touches;
}

/* tool paths are absolute; diff paths are relative */
function isTouchOf(touch: Touch, change: Change): boolean {
  return touch.path === change.path || touch.path.endsWith(`/${change.path}`);
}

/* touched newest first, then diff order */
function orderChanges(changes: readonly Change[], touches: readonly Touch[]): Change[] {
  const rows = changes.map((change) => ({
    change,
    at: touches.findLastIndex((touch) => isTouchOf(touch, change)),
  }));
  const touched = rows.filter((row) => row.at >= 0).toSorted((a, b) => b.at - a.at);

  return [...touched, ...rows.filter((row) => row.at < 0)].map((row) => row.change);
}

function changedOf(change: Change, touches: readonly Touch[]): ChangedArtifact {
  const touch = touches.findLast((found) => isTouchOf(found, change));

  return {
    path: change.path,
    name: fileNameOf(change.path),
    folder: folderOf(change.path),
    created: change.status === "added",
    additions: change.additions,
    deletions: change.deletions,
    blockId: touch?.blockId ?? null,
    ordinal: touch?.ordinal ?? null,
    from: touch?.from ?? null,
  };
}

/* a file in both stays shown, edited */
export function artifactListOf(blocks: readonly Block[], changes: readonly Change[]): ArtifactList {
  const live = changes.filter((change) => change.status !== "deleted");
  const touches = touchesOf(blocks);
  const isChanged = (path: string): boolean => live.some((change) => change.path === path);
  const shown = artifactsOf(blocks).map((entry) => ({ ...entry, edited: isChanged(entry.path) }));
  const shownPaths = new Set(shown.map((entry) => entry.path));
  const rest = orderChanges(
    live.filter((change) => !shownPaths.has(change.path)),
    touches,
  );
  const changed = rest.slice(0, CHANGED_CAP).map((change) => changedOf(change, touches));

  return {
    shown,
    changed,
    count: shown.length + changed.length,
    more: rest.length - changed.length,
  };
}

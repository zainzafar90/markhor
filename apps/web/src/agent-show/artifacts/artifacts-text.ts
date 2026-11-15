import { isPageFile } from "../../agent-pages/page-rule.ts";
import type { ChangedArtifact, ShownArtifact } from "./artifacts-changed-list.ts";

function kindWord(entry: ShownArtifact): string {
  if (entry.kind === "image") {
    return "image";
  }

  return isPageFile(entry) ? "page" : "file";
}

export function artifactsLabel(count: number): string {
  return `Artifacts, ${count} ${count === 1 ? "item" : "items"}`;
}

/* row reads name, kind, caption */
export function artifactRowLabel(entry: ShownArtifact, gone: boolean): string {
  const parts = [entry.name, kindWord(entry)];

  if (entry.edited) {
    parts.push("edited");
  }

  if (entry.caption !== null) {
    parts.push(entry.caption);
  }

  if (gone) {
    parts.push("not available");
  }

  return parts.join(", ");
}

export function changedRowLabel(entry: ChangedArtifact): string {
  const parts = [entry.name, entry.created ? "created" : "edited"];

  if (!entry.created && entry.additions !== null) {
    parts.push(`${entry.additions} added, ${entry.deletions ?? 0} removed`);
  }

  return parts.join(", ");
}

export function moreChangedText(more: number): string {
  return `${more} more changed ${more === 1 ? "file" : "files"} in Changes`;
}

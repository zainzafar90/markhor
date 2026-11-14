import { isPageFile } from "../../agent-pages/page-rule.ts";
import type { Artifact } from "./artifacts-list.ts";

function kindWord(entry: Artifact): string {
  if (entry.kind === "image") {
    return "image";
  }

  return isPageFile(entry) ? "page" : "file";
}

export function artifactsLabel(count: number): string {
  return `Artifacts, ${count} ${count === 1 ? "item" : "items"}`;
}

/* row reads name, kind, caption */
export function artifactRowLabel(entry: Artifact, gone: boolean): string {
  const parts = [entry.name, kindWord(entry)];

  if (entry.caption !== null) {
    parts.push(entry.caption);
  }

  if (gone) {
    parts.push("not available");
  }

  return parts.join(", ");
}

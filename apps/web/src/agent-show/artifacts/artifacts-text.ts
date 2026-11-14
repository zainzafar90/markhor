import type { Artifact } from "./artifacts-list.ts";

export function artifactsLabel(count: number): string {
  return `Artifacts, ${count} ${count === 1 ? "item" : "items"}`;
}

/* row reads name, kind, caption */
export function artifactRowLabel(entry: Artifact, gone: boolean): string {
  const parts = [entry.name, entry.kind === "image" ? "image" : "file"];

  if (entry.caption !== null) {
    parts.push(entry.caption);
  }

  if (gone) {
    parts.push("not available");
  }

  return parts.join(", ");
}

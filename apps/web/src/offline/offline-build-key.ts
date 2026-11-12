import { createHash, randomUUID } from "node:crypto";

export type BuildFile = { name: string; bytes: string | Uint8Array };

/* nonce: equal keys would share one cache */
export function offlineBuildKey(files: readonly BuildFile[]): string {
  const hash = createHash("sha256");

  for (const file of files.toSorted((a, b) => a.name.localeCompare(b.name))) {
    hash.update(file.name).update("\0").update(file.bytes).update("\0");
  }

  return `${hash.digest("hex").slice(0, 16)}-${randomUUID()}`;
}

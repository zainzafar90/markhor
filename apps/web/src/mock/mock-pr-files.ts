import type { DiffPatch } from "../contract/git/git-contract.ts";
import type { PrFile } from "../contract/git/pull-request-detail-contract.ts";
import type { PrCut } from "../contract/git/pull-request-facts-contract.ts";

export const BIG_PR = 5;
export const BIG_TOTAL = 600;
export const FILE_CAP = 500;

const SMALL_PATCH = "@@ -1,3 +1,4 @@\n keep\n-old\n+new\n+added\n tail\n";

function modified(path: string, over: Partial<PrFile> = {}): PrFile {
  return {
    path,
    old_path: null,
    status: "modified",
    additions: 2,
    deletions: 1,
    binary: false,
    too_large: false,
    ...over,
  };
}

export const SHARE_PATCH =
  "@@ -1,4 +1,5 @@\n export const share = true;\n-const open = false;\n+const open = true;\n+const close = false;\n export const sheet = 1;\n tail\n";

function bigFiles(): PrFile[] {
  const files = Array.from({ length: FILE_CAP }, (_, index) =>
    modified(`src/layout/part-${String(index).padStart(3, "0")}.ts`),
  );

  files[1] = modified("assets/hero.png", { binary: true, additions: null, deletions: null });
  files[2] = modified("src/layout/generated.json", { too_large: true, additions: 9000 });

  return files;
}

export function filesOf(number: number): { files: PrFile[]; cut: PrCut } {
  if (number === BIG_PR) {
    return { files: bigFiles(), cut: { shown: FILE_CAP, total: BIG_TOTAL } };
  }

  const files = [
    modified("src/share.ts", { additions: 3, deletions: 1 }),
    modified("src/header.tsx", { status: "renamed", old_path: "src/chat-header.tsx" }),
    modified("assets/share.png", {
      status: "added",
      binary: true,
      additions: null,
      deletions: null,
    }),
  ];

  return { files, cut: { shown: files.length, total: files.length } };
}

export function patchOf(path: string): DiffPatch {
  return { kind: "text", text: path === "src/share.ts" ? SHARE_PATCH : SMALL_PATCH };
}

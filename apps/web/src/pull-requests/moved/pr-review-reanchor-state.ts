import { useQueryClient, type QueryClient } from "@tanstack/react-query";
import { useEffect, useState } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import type { PrFile, PrFiles } from "../../contract/git/pull-request-detail-contract.ts";
import type { PrLineComment } from "../../contract/git/pull-request-write-contract.ts";
import { patchLines, type PatchLine } from "../../git/diff-patch.ts";
import { prPatchQuery, type PrSession } from "../pane/pr-queries.ts";
import { usePrScope } from "../pane/pr-scope.ts";
import { anchoringOf, type Anchoring } from "./pr-review-reanchor.ts";

export type ReanchorState =
  | { kind: "idle" }
  | { kind: "checking" }
  | { kind: "done"; anchoring: readonly Anchoring[] };

type Listing = { files: readonly PrFile[]; cut: boolean };

async function readLines(
  client: QueryClient,
  session: PrSession,
  at: { projectId: string; number: number; head: string },
  path: string,
): Promise<PatchLine[] | null> {
  const load = await client.fetchQuery(
    prPatchQuery(session, at.projectId, at.number, at.head, path),
  );

  if (load.kind !== "ok" || load.patch.patch.kind !== "text") {
    return null;
  }

  return patchLines(load.patch.patch.text);
}

function listingOf(files: PrFiles): Listing {
  return { files: files.files, cut: files.cut.shown < files.cut.total };
}

/* a file past the cut may exist */
async function anchoringFor(
  comment: PrLineComment,
  listing: Listing,
  read: (path: string) => Promise<PatchLine[] | null>,
): Promise<Anchoring> {
  const listed = listing.files.some((file) => file.path === comment.path);

  if (!listed) {
    return listing.cut ? "unchecked" : "outdated";
  }

  return anchoringOf(comment, listing.files, await read(comment.path));
}

type Checked = { of: readonly PrLineComment[]; anchoring: readonly Anchoring[] };

function unreadable(comments: readonly PrLineComment[]): Anchoring[] {
  return comments.map(() => "unchecked");
}

/* patches read only while asking */
export function useReanchor(comments: readonly PrLineComment[], enabled: boolean): ReanchorState {
  const scope = usePrScope();
  const session = useAppSession();
  const client = useQueryClient();
  const [checked, setChecked] = useState<Checked | null>(null);
  const { projectId, number, head, detail } = scope;

  useEffect(() => {
    if (!enabled) {
      return;
    }

    const section = detail.files;
    const at = { projectId, number, head };
    const reads = new Map<string, Promise<PatchLine[] | null>>();
    const read = (path: string): Promise<PatchLine[] | null> => {
      const known = reads.get(path) ?? readLines(client, session, at, path);

      reads.set(path, known);

      return known;
    };
    const work =
      section.state === "ready"
        ? Promise.all(
            comments.map((comment) => anchoringFor(comment, listingOf(section.data), read)),
          )
        : Promise.resolve(unreadable(comments));
    let live = true;

    void work.then((anchoring) => live && setChecked({ of: comments, anchoring }));

    return () => {
      live = false;
    };
  }, [enabled, comments, client, session, projectId, number, head, detail]);

  if (!enabled) {
    return { kind: "idle" };
  }

  return checked?.of === comments
    ? { kind: "done", anchoring: checked.anchoring }
    : { kind: "checking" };
}

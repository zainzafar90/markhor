import type { PrComment, PrThread } from "../../contract/git/pull-request-conversation-contract.ts";
import type { PrHeader } from "../../contract/git/pull-request-detail-contract.ts";
import {
  assemble,
  branchLine,
  left,
  MAX_COMMENT_CHARS,
  MAX_COMMENTS_PER_THREAD,
  MAX_ITEMS,
  prLines,
  readFullPr,
} from "./pr-handoff-message.ts";
import { clipChars, inlineCode, keepOwnLinks, oneLine, quoteLines } from "./pr-handoff-text.ts";

export function unresolvedThreads(threads: readonly PrThread[]): PrThread[] {
  return threads.filter((each) => !each.resolved);
}

function whereLine(thread: PrThread): string {
  const place = thread.line === null ? thread.path : `${thread.path}:${thread.line}`;
  const notes = [
    thread.outdated ? "outdated" : null,
    thread.line === null ? "line no longer exists" : null,
  ].filter((note) => note !== null);

  return `${inlineCode(place)}${notes.length > 0 ? ` (${notes.join(", ")})` : ""}`;
}

function commentLines(comment: PrComment, prUrl: string): string[] {
  const clipped = clipChars(comment.body, MAX_COMMENT_CHARS);
  const notes = [
    clipped.cut ? "(comment cut at 1,000 characters)" : null,
    comment.body_cut ? "(longer on GitHub)" : null,
  ].filter((note) => note !== null);

  return [
    `   ${oneLine(comment.author)} wrote:`,
    quoteLines(keepOwnLinks(clipped.text, prUrl)),
    ...notes,
  ];
}

function threadLines(thread: PrThread, index: number, prUrl: string): string[] {
  const shown = thread.comments.slice(0, MAX_COMMENTS_PER_THREAD);
  const hidden = thread.comments_cut.total - shown.length;
  const more = hidden > 0 ? [left(hidden, "comment")] : [];

  return [
    `${index + 1}. ${whereLine(thread)}`,
    ...shown.flatMap((comment) => commentLines(comment, prUrl)),
    ...more,
  ];
}

export function buildAddressReview(header: PrHeader, threads: readonly PrThread[]): string {
  const open = unresolvedThreads(threads);
  const listed = open
    .slice(0, MAX_ITEMS)
    .map((thread, index) => threadLines(thread, index, header.url));
  const extra = open.length - listed.length;
  const head = [
    "Address the review comments on this pull request.",
    ...prLines(header),
    branchLine(header),
    "",
    `Unresolved review threads (${open.length}):`,
  ];

  return assemble("address-review", head, listed, [
    ...(extra > 0 ? [left(extra, "unresolved thread")] : []),
    readFullPr(header),
  ]);
}

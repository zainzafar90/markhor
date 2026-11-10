import type { PrListRow } from "../../../contract/git/pull-request-list-contract.ts";
import { GROUP_LABELS, groupRows } from "../pr-rows.ts";
import type { ReviewDecision } from "../../../contract/git/pull-request-facts-contract.ts";

export type ReviewBucket = Exclude<ReviewDecision, "not_required"> | "none";

export const REVIEW_BUCKETS: readonly ReviewBucket[] = [
  "approved",
  "changes_requested",
  "review_required",
  "none",
];

export const REVIEW_BUCKET_LABELS: Record<ReviewBucket, string> = {
  approved: "Approved",
  changes_requested: "Changes requested",
  review_required: "Review required",
  none: "No review",
};

export type ReviewGroup = { bucket: ReviewBucket; rows: PrListRow[] };

/* not_required and unknown both read as no review */
export function bucketOf(row: PrListRow): ReviewBucket {
  return row.review === null || row.review === "not_required" ? "none" : row.review;
}

/* server order kept inside each bucket */
export function groupByReview(rows: readonly PrListRow[]): ReviewGroup[] {
  return REVIEW_BUCKETS.map((bucket) => ({
    bucket,
    rows: rows.filter((row) => bucketOf(row) === bucket),
  })).filter((group) => group.rows.length > 0);
}

export type ListGroup = { key: string; label: string; rows: PrListRow[] };

export function listGroups(rows: readonly PrListRow[], byReview: boolean): ListGroup[] {
  if (byReview) {
    return groupByReview(rows).map((each) => ({
      key: each.bucket,
      label: REVIEW_BUCKET_LABELS[each.bucket],
      rows: each.rows,
    }));
  }

  return groupRows(rows).map((each) => ({
    key: each.group,
    label: GROUP_LABELS[each.group],
    rows: each.rows,
  }));
}

const KEY = "markhor.pr.group-by-review";

export function readGroupByReview(storage: Pick<Storage, "getItem"> | null): boolean {
  try {
    return storage?.getItem(KEY) === "1";
  } catch {
    return false;
  }
}

export function writeGroupByReview(
  storage: Pick<Storage, "setItem" | "removeItem"> | null,
  on: boolean,
): void {
  try {
    if (on) {
      storage?.setItem(KEY, "1");
    } else {
      storage?.removeItem(KEY);
    }
  } catch (error) {
    console.warn("pull requests: cannot keep the review grouping choice", error);
  }
}

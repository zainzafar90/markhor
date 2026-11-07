import type { Decision } from "../contract/run/approval-contract.ts";

const TEXT_TAGS = ["INPUT", "TEXTAREA", "SELECT"];

/* typing in a field never answers */
export function isTextTarget(target: object | null): boolean {
  if (target === null || !("tagName" in target)) {
    return false;
  }

  if (TEXT_TAGS.includes(String(target.tagName).toUpperCase())) {
    return true;
  }

  return "isContentEditable" in target && target.isContentEditable === true;
}

/* mirrors Claude Code's own 1, 2, 3 numbering */
export function approvalKeyAction(
  key: string,
  target: object | null,
  offered: { session: boolean },
): Decision | null {
  if (isTextTarget(target)) {
    return null;
  }

  if (key === "1") {
    return "allow";
  }

  if (key === "2") {
    return offered.session ? "allow_session" : null;
  }

  return key === "3" ? "deny" : null;
}

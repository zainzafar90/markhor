import type { PrHeader } from "../../contract/git/pull-request-detail-contract.ts";

export type OpenChatPlan = { title: string; facts: string[]; note: string | null };

/* closed pull requests still open */
export function openChatPlan(header: PrHeader): OpenChatPlan {
  const closed = header.state === "merged" || header.state === "closed";

  return {
    title: `Open #${header.number} in a worktree`,
    facts: [
      `Branch ${header.head_branch} into base ${header.base_branch}`,
      "Starts a chat in the new worktree",
      "Your project folder is left as it is",
    ],
    note: closed ? `This pull request is ${header.state}; its head is opened as it was.` : null,
  };
}

const CREATE_OPTIONAL = ["harness", "project_id", "mode", "subagents"];

/* summary fields a server may omit */
export const CONVERSATION_OPTIONAL: Record<string, readonly string[]> = {
  "conversation-create.json": CREATE_OPTIONAL,
  "conversation-create-with-harness.json": CREATE_OPTIONAL,
  "conversation-create-in-project.json": CREATE_OPTIONAL,
  "event-conversation-created.json": ["project_id"],
  "event-conversation-created-in-project.json": ["project_id"],
  "conversation-archive.json": ["remove_worktree"],
  "conversation-list-outcome.json": ["last_run_outcome", "pending_ask", "reason"],
  "event-run-ended.json": ["account"],
  "block-run-status-account.json": ["reason", "account", "started_at", "ended_at"],
};

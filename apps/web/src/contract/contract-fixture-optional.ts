/* fields added later; older servers omit them */
export const GROWN_OPTIONAL: Record<string, readonly string[]> = {
  "reply-models.json": ["context_window", "accepts_images"],
  "reply-agent-cli-list.json": ["latest_version", "update_available"],
  "reply-antigravity-signing-in.json": ["authorization_url"],
  "terminal-sign-in-open.json": ["method_id"],
  "reply-terminal.json": ["viewers"],
  "reply-terminal-viewers.json": ["viewers"],
  "reply-terminal-list.json": ["viewers"],
  "reply-todos.json": ["explanation"],
  "run-todos-explained-envelope.json": ["explanation"],
  "reply-turn-diff-raw-name.json": ["path_hex", "old_path_hex"],
  "reply-import-candidates.json": ["accounts"],
  "reply-turn-list.json": ["start_saved"],
  "reply-pr-detail.json": ["body_reactions", "reactions"],
  "event-run-started.json": ["harness", "acp_agent"],
  "block-page-active-run.json": ["command_id"],
  "block-page-chat-open.json": ["import", "todos", "explanation"],
};

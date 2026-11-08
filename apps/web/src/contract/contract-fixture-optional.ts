/* fields added later; older servers omit them */
export const GROWN_OPTIONAL: Record<string, readonly string[]> = {
  "reply-models.json": ["context_window", "accepts_images"],
  "reply-agent-cli-list.json": ["latest_version", "update_available"],
  "reply-todos.json": ["explanation"],
  "run-todos-explained-envelope.json": ["explanation"],
};

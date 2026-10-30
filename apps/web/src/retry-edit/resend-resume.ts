import { failureMessage, type MarkhorApi } from "../api/markhor-api.ts";

/* a failed run paused the queue; the retry must not wait behind it */
export async function resumeAfterRetry(
  api: Pick<MarkhorApi, "resumeQueue">,
  chat: string,
  onUnauthorized: () => void,
): Promise<string | null> {
  const resumed = await api.resumeQueue(chat);

  return resumed.kind === "ok" ? null : failureMessage(resumed, onUnauthorized);
}

import { backoffDelayMs } from "../api/retry-backoff.ts";
import { describeFailure } from "../api/markhor-api.ts";
import type { ApiResult } from "../api/api-result.ts";
import {
  MAX_CHUNK_BYTES,
  type AttachmentStatus,
  type NewAttachment,
} from "../contract/workspace/attachment-contract.ts";
import type { OutboxClock } from "../send/send-outbox.ts";
import type { AttachmentApi } from "./attachment-api.ts";

export type UploadDeps = {
  api: Pick<AttachmentApi, "createAttachment" | "attachmentStatus" | "putAttachmentChunk">;
  clock: Pick<OutboxClock, "setTimeout">;
};

type UploadJob = { conversationId: string; body: NewAttachment; blob: Blob };

type UploadHooks = {
  cancelled(): boolean;
  progress(sent: number): void;
  /* a transient failure; it retries on its own */
  waiting(reason: string): void;
};

export type UploadEnd =
  | { kind: "ready" }
  | { kind: "failed"; reason: string }
  | { kind: "cancelled" };

type Failure = Exclude<ApiResult<AttachmentStatus>, { kind: "ok" }>;

type Step = "create" | "put" | "status";

/* unknown outcomes and server blips retry */
function isTransient(failure: Failure): boolean {
  if (failure.kind === "unknown") {
    return true;
  }

  return (
    ["persistence_failed", "rate_limited"].includes(failure.error.error) || failure.status >= 500
  );
}

function wait(clock: UploadDeps["clock"], ms: number): Promise<void> {
  return new Promise((resolve) => {
    clock.setTimeout(resolve, ms);
  });
}

function call(
  deps: UploadDeps,
  job: UploadJob,
  step: Step,
  offset: number,
): Promise<ApiResult<AttachmentStatus>> {
  const id = job.body.attachment_id;

  switch (step) {
    case "create": {
      return deps.api.createAttachment(job.conversationId, job.body);
    }
    case "status": {
      return deps.api.attachmentStatus(id);
    }
    case "put": {
      const end = Math.min(offset + MAX_CHUNK_BYTES, job.body.size);

      return deps.api.putAttachmentChunk(id, offset, job.blob.slice(offset, end));
    }
  }
}

/* sequential chunks; resumes from the server's received */
export async function uploadAttachment(
  deps: UploadDeps,
  job: UploadJob,
  hooks: UploadHooks,
): Promise<UploadEnd> {
  let status: AttachmentStatus | null = null;
  let step: Step = "create";
  let refusedAt: number | null = null;
  let reason = "";
  let attempt = 0;

  while (!hooks.cancelled()) {
    if (status !== null && status.state !== "uploading") {
      return { kind: "ready" };
    }

    const offset = status?.received ?? 0;
    const result = await call(deps, job, step, offset);

    if (result.kind === "ok") {
      const noProgress = refusedAt !== null && result.value.received === refusedAt;

      status = result.value;
      attempt = 0;
      hooks.progress(status.received);

      if (step === "status" && noProgress && status.state === "uploading") {
        return { kind: "failed", reason };
      }

      refusedAt = null;
      step = "put";
      continue;
    }

    reason = describeFailure(result);

    if (isTransient(result)) {
      hooks.waiting(reason);
      step = status === null ? "create" : "status";
      await wait(deps.clock, backoffDelayMs(attempt));
      attempt += 1;
      continue;
    }

    if (step !== "put") {
      return { kind: "failed", reason };
    }

    /* a refused chunk: ask where the server is */
    refusedAt = offset;
    step = "status";
  }

  return { kind: "cancelled" };
}

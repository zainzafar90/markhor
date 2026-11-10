import type {
  ResumeOffer,
  ResumeOfferReply,
  ScheduleTaskView,
} from "../contract/schedule/schedule-task-contract.ts";
import { formatClock } from "./schedule-describe.ts";
import type { CommandState } from "./use-schedule-command.ts";

/* zone undefined is the device's own clock */
export function resumeLabel(offer: ResumeOffer, timeZone?: string): string {
  return `Resume at reset (${formatClock(offer.resets_at, timeZone)})`;
}

/* only the chat's last run can be resumed */
export function offerFor(reply: ResumeOfferReply, runId: string): ResumeOffer | null {
  return reply.offer !== null && reply.offer.run_id === runId ? reply.offer : null;
}

type ResumeInput = {
  offer: ResumeOffer | null;
  /* the once task a click made */
  task: ScheduleTaskView | null;
  command: CommandState;
};

export type ResumeView =
  | { kind: "hidden" }
  | { kind: "offer"; label: string; pending: boolean; error: string | null }
  | { kind: "scheduled"; label: string; pending: boolean; error: string | null };

function scheduledText(task: ScheduleTaskView, timeZone?: string): string {
  return task.next_due_at === null
    ? "Resume scheduled"
    : `Resumes at ${formatClock(task.next_due_at, timeZone)}`;
}

/* ported from T3 Code (MIT): packages/shared/src/orchestrationV2ThreadError.ts */
export function usageLimitResetAt(
  offer: ResumeOffer | null,
  runId: string | null,
  now: number,
): string | null {
  if (offer === null || runId === null || offer.run_id !== runId) {
    return null;
  }

  const at = Date.parse(offer.resets_at);

  return Number.isFinite(at) && at > now ? offer.resets_at : null;
}

export function usageLimitNote(resetsAt: string, timeZone?: string): string {
  return `Usage limit resets at ${formatClock(resetsAt, timeZone)}`;
}

export function resumeView(input: ResumeInput, timeZone?: string): ResumeView {
  const pending = input.command.kind === "pending";
  const error = input.command.kind === "failed" ? input.command.message : null;

  if (input.task !== null) {
    return { kind: "scheduled", label: scheduledText(input.task, timeZone), pending, error };
  }

  if (input.offer === null) {
    return { kind: "hidden" };
  }

  /* armed by any device or auto-resume */
  if (input.offer.armed !== undefined) {
    const label = `Resumes at ${formatClock(input.offer.armed.resumes_at, timeZone)}`;

    return { kind: "scheduled", label, pending, error };
  }

  return { kind: "offer", label: resumeLabel(input.offer, timeZone), pending, error };
}

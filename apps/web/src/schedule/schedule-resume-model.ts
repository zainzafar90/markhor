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

export type ResumeInput = {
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

export function resumeView(input: ResumeInput, timeZone?: string): ResumeView {
  const pending = input.command.kind === "pending";
  const error = input.command.kind === "failed" ? input.command.message : null;

  if (input.task !== null) {
    return { kind: "scheduled", label: scheduledText(input.task, timeZone), pending, error };
  }

  if (input.offer === null) {
    return { kind: "hidden" };
  }

  return { kind: "offer", label: resumeLabel(input.offer, timeZone), pending, error };
}

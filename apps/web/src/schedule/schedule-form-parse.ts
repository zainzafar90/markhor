import type { Schedule, ScheduleTarget } from "../contract/schedule/schedule-plan-contract.ts";
import type {
  CreateScheduleTask,
  UpdateScheduleTask,
} from "../contract/schedule/schedule-request-contract.ts";
import type { ScheduleForm } from "./schedule-form.ts";
import {
  everyMinutes,
  nameProblem,
  onceProblem,
  promptProblem,
  timeProblem,
  zoneProblem,
} from "./schedule-form-rules.ts";

/* keys: name, prompt, once, time, every, timeZone, target */
export type FormErrors = Readonly<Record<string, string>>;

export type ScheduleDraft = {
  name: string;
  prompt: string;
  schedule: Schedule;
  time_zone: string;
  target: ScheduleTarget;
  enabled: boolean;
  catch_up_minutes: number;
  limit_guard_percent: number;
};

type ParsedForm = { ok: true; draft: ScheduleDraft } | { ok: false; errors: FormErrors };

type Parsed<T> = { ok: true; value: T } | { ok: false; errors: FormErrors };

function parseSchedule(form: ScheduleForm): Parsed<Schedule> {
  if (form.kind === "once") {
    const problem = onceProblem(form.onceAt);

    return problem === null
      ? { ok: true, value: { kind: "once", at: form.onceAt } }
      : { ok: false, errors: { once: problem } };
  }

  if (form.kind === "at_time") {
    const problem = timeProblem(form.time);

    return problem === null
      ? { ok: true, value: { kind: "at_time", time: form.time, weekdays: form.weekdays } }
      : { ok: false, errors: { time: problem } };
  }

  const every = everyMinutes(form.everyAmount, form.everyUnit);

  return every.ok
    ? { ok: true, value: { kind: "every", minutes: every.minutes } }
    : { ok: false, errors: { every: every.problem } };
}

function optionalText(text: string): string | null {
  return text.trim() === "" ? null : text.trim();
}

function parseTarget(form: ScheduleForm): Parsed<ScheduleTarget> {
  if (form.targetKind === "chat") {
    return form.conversationId === ""
      ? { ok: false, errors: { target: "Pick a chat." } }
      : { ok: true, value: { kind: "chat", conversation_id: form.conversationId } };
  }

  if (form.projectId === "") {
    return { ok: false, errors: { target: "Pick a project." } };
  }

  return {
    ok: true,
    value: {
      kind: "new_chat",
      project_id: form.projectId,
      mode: form.mode,
      harness: form.harness,
      ...(form.acpAgent !== null && { acp_agent: form.acpAgent }),
      model: optionalText(form.model),
      effort: optionalText(form.effort),
    },
  };
}

function fieldErrors(form: ScheduleForm): Record<string, string> {
  const problems: Record<string, string | null> = {
    name: nameProblem(form.name),
    prompt: promptProblem(form.prompt),
    timeZone: zoneProblem(form.timeZone),
  };
  const found: Record<string, string> = {};

  for (const [field, problem] of Object.entries(problems)) {
    if (problem !== null) {
      found[field] = problem;
    }
  }

  return found;
}

export function parseForm(form: ScheduleForm): ParsedForm {
  const schedule = parseSchedule(form);
  const target = parseTarget(form);
  const errors = {
    ...fieldErrors(form),
    ...(schedule.ok ? {} : schedule.errors),
    ...(target.ok ? {} : target.errors),
  };

  if (!schedule.ok || !target.ok || Object.keys(errors).length > 0) {
    return { ok: false, errors };
  }

  return {
    ok: true,
    draft: {
      name: form.name.trim(),
      prompt: form.prompt.trim(),
      schedule: schedule.value,
      time_zone: form.timeZone,
      target: target.value,
      enabled: form.enabled,
      catch_up_minutes: form.catchUpMinutes,
      limit_guard_percent: form.limitGuardPercent,
    },
  };
}

export function toCreateBody(draft: ScheduleDraft, taskId: string): CreateScheduleTask {
  return { task_id: taskId, ...draft };
}

export function toUpdateBody(draft: ScheduleDraft, expectedVersion: number): UpdateScheduleTask {
  return {
    expected_version: expectedVersion,
    name: draft.name,
    prompt: draft.prompt,
    schedule: draft.schedule,
    time_zone: draft.time_zone,
    target: draft.target,
    catch_up_minutes: draft.catch_up_minutes,
    limit_guard_percent: draft.limit_guard_percent,
  };
}

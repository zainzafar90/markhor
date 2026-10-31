import { useQueryClient } from "@tanstack/react-query";
import { useCallback, useRef, useState } from "react";

import { uuidV7 } from "../api/uuid-v7.ts";
import type { AppSession } from "../app/app-session.ts";
import type { ScheduleTaskView } from "../contract/schedule/schedule-task-contract.ts";
import { emptyForm, formFromTask, type ScheduleForm } from "./schedule-form.ts";
import {
  parseForm,
  toCreateBody,
  toUpdateBody,
  type FormErrors,
  type ScheduleDraft,
} from "./schedule-form-parse.ts";
import { invalidateSchedule, scheduleListKey } from "./schedule-queries.ts";
import { deviceTimeZone } from "./schedule-zone.ts";
import { useScheduleCommand, type ScheduleCommand } from "./use-schedule-command.ts";

export type EditorTarget = { kind: "create" } | { kind: "edit"; task: ScheduleTaskView };

export type ScheduleEditor = {
  form: ScheduleForm;
  errors: FormErrors;
  command: ScheduleCommand;
  /* set after a conflict reloaded the form */
  notice: string | null;
  change(patch: Partial<ScheduleForm>): void;
  submit(): void;
};

function initialForm(target: EditorTarget): ScheduleForm {
  return target.kind === "edit" ? formFromTask(target.task) : emptyForm(deviceTimeZone());
}

export function useScheduleEditor(
  session: AppSession,
  target: EditorTarget,
  onSaved: () => void,
): ScheduleEditor {
  const client = useQueryClient();
  const command = useScheduleCommand(session);
  const [form, setForm] = useState(() => initialForm(target));
  const [errors, setErrors] = useState<FormErrors>({});
  const [notice, setNotice] = useState<string | null>(null);
  const taskId = useRef(target.kind === "edit" ? target.task.task_id : uuidV7());
  const version = useRef(target.kind === "edit" ? target.task.version : 0);
  const envKey = session.environment.key;

  const reload = useCallback(
    async (message: string): Promise<void> => {
      const result = await session.api.listScheduleTasks();

      if (result.kind !== "ok") {
        setNotice(`${message} The latest version didn't load; close this and try again.`);
        return;
      }

      client.setQueryData(scheduleListKey(envKey), result.value);

      const latest = result.value.tasks.find((task) => task.task_id === taskId.current);

      if (latest === undefined) {
        setNotice("This task was deleted on another device.");
        return;
      }

      version.current = latest.version;
      setForm(formFromTask(latest));
      setNotice(`${message} Your edits were not saved.`);
    },
    [session, client, envKey],
  );

  const save = useCallback(
    async (draft: ScheduleDraft): Promise<void> => {
      const call =
        target.kind === "create"
          ? () => session.api.createScheduleTask(toCreateBody(draft, taskId.current))
          : () =>
              session.api.updateScheduleTask(taskId.current, toUpdateBody(draft, version.current));
      const outcome = await command.run(call);

      if (outcome.kind === "ok") {
        await invalidateSchedule(client, envKey);
        onSaved();
        return;
      }

      if (outcome.kind === "conflict") {
        command.reset();
        await reload(outcome.message);
      }
    },
    [target.kind, session, command, client, envKey, onSaved, reload],
  );

  const submit = useCallback((): void => {
    const parsed = parseForm(form);

    setNotice(null);
    setErrors(parsed.ok ? {} : parsed.errors);

    if (parsed.ok) {
      void save(parsed.draft);
    }
  }, [form, save]);

  const change = useCallback((patch: Partial<ScheduleForm>): void => {
    setForm((current) => ({ ...current, ...patch }));
  }, []);

  return { form, errors, command, notice, change, submit };
}

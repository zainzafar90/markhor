import { readExact } from "../contract-reader.ts";

/* conversation_id is null; clients refetch */
export type ScheduleEventBody = { type: "schedule.changed"; data: Record<string, never> };

export function scheduleEventType(type: string): ScheduleEventBody["type"] | undefined {
  return type === "schedule.changed" ? type : undefined;
}

export function readScheduleEvent(
  type: ScheduleEventBody["type"],
  value: unknown,
  path: string,
): ScheduleEventBody {
  readExact(value, path, []);

  return { type, data: {} };
}

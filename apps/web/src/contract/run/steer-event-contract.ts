import { readExact } from "../contract-reader.ts";

/* a steer's life after command.accepted */
export type SteerEventBody =
  /* reason: the agent refused the steer */
  | { type: "command.requeued"; data: { queue_position: number; reason?: string } }
  | { type: "command.promoted"; data: Record<string, never> }
  | { type: "run.steer_delivered"; data: Record<string, never> };

export function readSteerEvent(
  type: SteerEventBody["type"],
  value: unknown,
  path: string,
): SteerEventBody {
  if (type === "command.requeued") {
    const data = readExact(value, path, ["queue_position"], ["reason"]);
    const reason = data.nullableStr("reason");

    return {
      type,
      data: {
        queue_position: data.uint("queue_position"),
        ...(reason !== null && { reason }),
      },
    };
  }

  readExact(value, path, []);

  return { type, data: {} };
}

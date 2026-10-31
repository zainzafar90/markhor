import { readExact } from "../contract-reader.ts";

/* a steer's life after command.accepted */
export type SteerEventBody =
  | { type: "command.requeued"; data: { queue_position: number } }
  | { type: "command.promoted"; data: Record<string, never> }
  | { type: "run.steer_delivered"; data: Record<string, never> };

export function readSteerEvent(
  type: SteerEventBody["type"],
  value: unknown,
  path: string,
): SteerEventBody {
  if (type === "command.requeued") {
    const data = readExact(value, path, ["queue_position"]);

    return { type, data: { queue_position: data.uint("queue_position") } };
  }

  readExact(value, path, []);

  return { type, data: {} };
}

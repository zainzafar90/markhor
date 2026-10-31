import { readExact, readNullableUuid, readOptionalUuid, readUuid } from "../contract-reader.ts";

/* only a queued command can change */
export type EditCommand = { text: string };

/* Send now: the queued row becomes a steer */
export type SteerQueued = {
  expected_run_id: string;
  expected_environment_id: string | null;
  text: string;
};

/* before null: to the back of the queue */
export type MoveCommand = { before: string | null };

/* new places; old ones swap among themselves */
export type QueueMove = { command_id: string; queue_position: number; ordinal: number };

export type QueueEventBody =
  | { type: "command.edited"; data: EditCommand }
  | { type: "queue.reordered"; data: { moves: QueueMove[] } };

export function readEditCommand(value: unknown): EditCommand {
  return { text: readExact(value, "edit", ["text"]).str("text") };
}

export function readSteerQueued(value: unknown): SteerQueued {
  const body = readExact(value, "steer", ["expected_run_id", "text"], ["expected_environment_id"]);

  return {
    expected_run_id: readUuid(body, "expected_run_id"),
    expected_environment_id: readOptionalUuid(body, "expected_environment_id"),
    text: body.str("text"),
  };
}

export function readMoveCommand(value: unknown): MoveCommand {
  return { before: readNullableUuid(readExact(value, "move", ["before"]), "before") };
}

function readMove(value: unknown, path: string): QueueMove {
  const move = readExact(value, path, ["command_id", "queue_position", "ordinal"]);

  return {
    command_id: readUuid(move, "command_id"),
    queue_position: move.uint("queue_position"),
    ordinal: move.uint("ordinal"),
  };
}

export function readQueueEvent(
  type: QueueEventBody["type"],
  value: unknown,
  path: string,
): QueueEventBody {
  if (type === "command.edited") {
    return { type, data: { text: readExact(value, path, ["text"]).str("text") } };
  }

  const moves = readExact(value, path, ["moves"])
    .list("moves")
    .map((item, index) => readMove(item, `${path}.moves[${index}]`));

  return { type, data: { moves } };
}

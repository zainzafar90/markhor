import { fail, readExact, readTag } from "../contract-reader.ts";

/* local is the hub itself */
export type Machine = { kind: "local" } | { kind: "peer"; peer_id: string };

export function readMachine(value: unknown, path: string): Machine {
  const kind = readTag(value, path, "kind");

  if (kind === "local") {
    readExact(value, path, ["kind"]);

    return { kind: "local" };
  }

  if (kind === "peer") {
    const peer = readExact(value, path, ["kind", "peer_id"]);

    return { kind: "peer", peer_id: peer.str("peer_id") };
  }

  return fail(`${path}.kind`, "expected local or peer");
}

export function sameMachine(left: Machine, right: Machine): boolean {
  if (left.kind === "local" || right.kind === "local") {
    return left.kind === right.kind;
  }

  return left.peer_id === right.peer_id;
}

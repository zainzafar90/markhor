export type GroupSlot =
  | { kind: "head"; members: readonly string[]; atEnd: boolean }
  | { kind: "member" };

const MEMBER: GroupSlot = { kind: "member" };

/* tool calls and thinking fold together */
export function isFoldable(blockId: string): boolean {
  return blockId.startsWith("tool:") || blockId.startsWith("rsn:");
}

/* runs of two or more fold under the first */
export function groupSlots(order: readonly string[]): ReadonlyMap<string, GroupSlot> {
  const slots = new Map<string, GroupSlot>();
  let start = 0;

  while (start < order.length) {
    let end = start;

    while (end < order.length && isFoldable(order[end] ?? "")) {
      end += 1;
    }

    const members = order.slice(start, end);
    const [head, ...rest] = members;

    if (head !== undefined && rest.length > 0) {
      slots.set(head, { kind: "head", members, atEnd: end === order.length });
      rest.forEach((id) => slots.set(id, MEMBER));
    }

    start = Math.max(end, start + 1);
  }

  return slots;
}

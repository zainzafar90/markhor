export type GroupSlot =
  | { kind: "head"; members: readonly string[]; atEnd: boolean }
  | { kind: "member"; head: string };

/* tool calls and thinking fold together */
function isToolOrThought(blockId: string): boolean {
  return blockId.startsWith("tool:") || blockId.startsWith("rsn:");
}

/* standalone never folds; parked folds alone */
export function groupSlots(
  order: readonly string[],
  standalone: (blockId: string) => boolean = () => false,
  partition: (blockId: string) => string = () => "",
  parked: (blockId: string) => boolean = () => false,
): ReadonlyMap<string, GroupSlot> {
  const isFoldable = (blockId: string): boolean => isToolOrThought(blockId) || parked(blockId);

  const slots = new Map<string, GroupSlot>();
  let start = 0;

  while (start < order.length) {
    let end = start;
    const part = partition(order[start] ?? "");

    while (
      end < order.length &&
      isFoldable(order[end] ?? "") &&
      !standalone(order[end] ?? "") &&
      partition(order[end] ?? "") === part
    ) {
      end += 1;
    }

    const members = order.slice(start, end);
    const [head, ...rest] = members;

    if (head !== undefined && (rest.length > 0 || parked(head))) {
      slots.set(head, { kind: "head", members, atEnd: end === order.length });
      rest.forEach((id) => slots.set(id, { kind: "member", head }));
    }

    start = Math.max(end, start + 1);
  }

  return slots;
}

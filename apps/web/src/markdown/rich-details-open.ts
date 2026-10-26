/* what the walk needs; any DOM element fits */
export type TreeNode = {
  tagName: string;
  parentElement: TreeNode | null;
  open?: boolean;
};

/* true when it opened something, so the caller re-measures */
export function openDetailsAround(start: TreeNode | null): boolean {
  let opened = false;

  for (let node = start; node !== null; node = node.parentElement) {
    if (node.tagName === "DETAILS" && node.open === false) {
      node.open = true;
      opened = true;
    }
  }

  return opened;
}

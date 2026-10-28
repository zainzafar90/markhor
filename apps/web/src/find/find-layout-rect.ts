type Rectangle = { top: number; bottom: number; left: number; right: number };

export function layoutRect(rect: Rectangle, closed: readonly Rectangle[]): Rectangle {
  if (rect.top !== 0 || rect.bottom !== 0 || rect.left !== 0 || rect.right !== 0) {
    return rect;
  }

  return closed.findLast((box) => box.bottom > box.top) ?? rect;
}

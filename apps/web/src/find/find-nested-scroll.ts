type Box = { top: number; bottom: number; left: number; right: number };

export function revealOffset(match: Box, box: Box): { top: number; left: number } {
  return {
    top:
      match.top < box.top || match.bottom > box.bottom
        ? (match.top + match.bottom - box.top - box.bottom) / 2
        : 0,
    left:
      match.left < box.left || match.right > box.right
        ? (match.left + match.right - box.left - box.right) / 2
        : 0,
  };
}

export function revealNestedMatch(range: Range, viewport: Element): void {
  for (
    let node = range.startContainer.parentElement;
    node !== null && node !== viewport;
    node = node.parentElement
  ) {
    const style = getComputedStyle(node);
    const offset = revealOffset(range.getBoundingClientRect(), node.getBoundingClientRect());

    if (node.scrollHeight > node.clientHeight && /auto|scroll|hidden/.test(style.overflowY)) {
      node.scrollTop += offset.top;
    }

    if (node.scrollWidth > node.clientWidth && /auto|scroll|hidden/.test(style.overflowX)) {
      node.scrollLeft += offset.left;
    }
  }
}

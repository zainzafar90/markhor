let opener: Element | null | undefined;

/* the focus owner when find opened, before its chunk loaded */
export function noteFindOpener(): void {
  opener = document.activeElement;
}

/* false once focus moved on while the chunk loaded */
export function focusStillWithOpener(): boolean {
  const active = document.activeElement;
  const noted = opener;

  opener = undefined;

  return noted === undefined || active === noted || active === null || active === document.body;
}

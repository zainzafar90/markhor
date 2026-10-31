let opener: Element | null | undefined;

/* who held focus when find opened */
export function noteFindOpener(): void {
  opener = document.activeElement;
}

/* false once focus moved during chunk load */
export function focusStillWithOpener(): boolean {
  const active = document.activeElement;
  const noted = opener;

  opener = undefined;

  return noted === undefined || active === noted || active === null || active === document.body;
}

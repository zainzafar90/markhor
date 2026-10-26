/* S29: idle seconds with the pane hidden; minutes of the open-pane trace (0 skips it) */
export type PrsTraceSizes = { hiddenSeconds: number; openMinutes: number };

export const PRS_FULL: PrsTraceSizes = { hiddenSeconds: 600, openMinutes: 10 };

export const PRS_QUICK: PrsTraceSizes = { hiddenSeconds: 5, openMinutes: 0 };

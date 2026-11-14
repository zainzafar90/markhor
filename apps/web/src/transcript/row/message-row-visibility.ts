export type RowSignals = {
  hover: boolean;
  /* keyboard focus inside the row */
  focus: boolean;
  /* tapped open on a phone */
  revealed: boolean;
  menuOpen: boolean;
};

/* only the time rests; phones tap to reveal */
export function actionsVisible(signals: RowSignals): boolean {
  return Object.values(signals).some(Boolean);
}

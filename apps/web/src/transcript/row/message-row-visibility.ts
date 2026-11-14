export type RowSignals = {
  hover: boolean;
  /* keyboard focus inside the row */
  focus: boolean;
  touch: boolean;
  newest: boolean;
  /* tapped open on a phone */
  revealed: boolean;
  menuOpen: boolean;
};

/* agent and time never hide */
export function actionsVisible(signals: RowSignals): boolean {
  return Object.values(signals).some(Boolean);
}

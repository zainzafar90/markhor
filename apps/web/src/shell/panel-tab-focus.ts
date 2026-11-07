
export type FocusRequest = { wanted: string | null };

export function createFocusRequest(): FocusRequest {
  return { wanted: null };
}

export function requestFocus(request: FocusRequest, pane: string): void {
  request.wanted = pane;
}

/* true once, on the requested pane */
export function takeFocus(request: FocusRequest, pane: string, visible: boolean): boolean {
  if (request.wanted !== pane || !visible) {
    return false;
  }

  request.wanted = null;
  return true;
}

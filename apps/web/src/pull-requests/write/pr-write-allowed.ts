export function prWriteAllowed(online: boolean, busy: boolean): boolean {
  return online && !busy;
}

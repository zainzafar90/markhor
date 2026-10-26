/* the browser's own zone; new tasks start there */
export function deviceTimeZone(): string {
  return Intl.DateTimeFormat().resolvedOptions().timeZone;
}

export function knownTimeZones(): string[] {
  return Intl.supportedValuesOf("timeZone");
}

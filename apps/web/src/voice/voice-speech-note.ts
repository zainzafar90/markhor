export function speechNote(desktop: boolean): string {
  return desktop
    ? "Replies are read on this Mac with its system voice."
    : "Replies are read by this browser's own voice on this device.";
}

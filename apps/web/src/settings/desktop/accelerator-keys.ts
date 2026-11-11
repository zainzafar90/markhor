const MARKS: Record<string, string> = {
  cmdorctrl: "⌘",
  commandorcontrol: "⌘",
  cmd: "⌘",
  command: "⌘",
  super: "⌘",
  meta: "⌘",
  ctrl: "⌃",
  control: "⌃",
  alt: "⌥",
  option: "⌥",
  shift: "⇧",
};

/* Electron token to keycaps; this Mac only */
export function acceleratorKeys(token: string): string[] {
  return token
    .split("+")
    .map((part) => part.trim())
    .filter((part) => part !== "")
    .map((part) => MARKS[part.toLowerCase()] ?? (part.length === 1 ? part.toUpperCase() : part));
}

import type { DeviceKind } from "../contract/workspace/device-contract.ts";

export const KIND_LABEL: Record<DeviceKind, string> = {
  phone: "Phone",
  tablet: "Tablet",
  computer: "Computer",
  hub: "Hub",
};

export const READ_ONLY_REASON =
  "Read-only: only owner devices can change devices. Owners are paired on the server's machine with markhor pair.";

const MINUTE = 60;
const HOUR = 3_600;
const DAY = 86_400;

/* the largest unit that fits, so a row stays short */
export function ageText(seconds: number): string {
  if (seconds < MINUTE) {
    return "just now";
  }

  if (seconds < HOUR) {
    return `${Math.floor(seconds / MINUTE)} min ago`;
  }

  if (seconds < DAY) {
    return `${Math.floor(seconds / HOUR)} h ago`;
  }

  return `${Math.floor(seconds / DAY)} d ago`;
}

/* null: the server has not seen it since tracking began */
export function lastSeenText(lastSeenUnix: number | null, nowSecs: number): string {
  if (lastSeenUnix === null) {
    return "Not seen yet";
  }

  const age = Math.max(0, nowSecs - lastSeenUnix);

  return age < MINUTE ? "Active now" : `Seen ${ageText(age)}`;
}

export function pairedText(pairedAtUnix: number, nowSecs: number): string {
  return `Paired ${ageText(Math.max(0, nowSecs - pairedAtUnix))}`;
}

export function kindLabel(kind: DeviceKind | null): string {
  return kind === null ? "Device" : KIND_LABEL[kind];
}

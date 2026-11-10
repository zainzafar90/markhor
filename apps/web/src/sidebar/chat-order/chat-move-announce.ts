import { reorderKeys, type DropPlace } from "../sidebar-sort.ts";

export function moveAnnouncement(
  title: string,
  run: readonly string[],
  moved: string,
  target: string,
  place: DropPlace,
): string {
  const at = reorderKeys(run, moved, target, place).indexOf(moved) + 1;

  return `Moved ${title} to position ${at} of ${run.length}`;
}

/* one hidden polite region, made on first use */
export function announceChatMove(text: string): void {
  let region = document.getElementById("chat-move-status");

  if (region === null) {
    region = document.createElement("p");
    region.id = "chat-move-status";
    region.className = "visually-hidden";
    region.setAttribute("role", "status");
    document.body.append(region);
  }

  region.textContent = text;
}

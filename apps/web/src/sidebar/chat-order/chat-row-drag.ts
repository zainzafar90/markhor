import type { DragEvent, KeyboardEvent } from "react";

import type { DropPlace } from "../sidebar-sort.ts";
import { placeOf } from "../use-project-drag.ts";
import type { ChatNeighbours } from "./sidebar-chat-order.ts";

const ORDER_MIME = "application/x-markhor-chat-order";

export type ChatMove = (target: string, place: DropPlace) => void;

/* data attributes: no re-render, no shift */
export function startChatMove(event: DragEvent<HTMLElement>, id: string): void {
  event.dataTransfer.setData(ORDER_MIME, id);
  event.currentTarget.dataset.dragging = "true";
}

export function endChatMove(event: DragEvent<HTMLElement>): void {
  delete event.currentTarget.dataset.dragging;
}

export function overChat(event: DragEvent<HTMLElement>): void {
  if (event.dataTransfer.types.includes(ORDER_MIME)) {
    event.preventDefault();
    event.currentTarget.dataset.drop = placeOf(event);
  }
}

export function leaveChat(event: DragEvent<HTMLElement>): void {
  delete event.currentTarget.dataset.drop;
}

export function dropChat(
  event: DragEvent<HTMLElement>,
  target: string,
  move: (id: string, target: string, place: DropPlace) => void,
): void {
  const moved = event.dataTransfer.getData(ORDER_MIME);
  const place = placeOf(event);

  delete event.currentTarget.dataset.drop;

  if (moved !== "") {
    event.preventDefault();
    move(moved, target, place);
  }
}

/* Alt+Up and Alt+Down; true when handled */
export function moveByKey(
  event: KeyboardEvent<HTMLElement>,
  near: ChatNeighbours | undefined,
  move: ChatMove,
): boolean {
  const up = event.key === "ArrowUp";

  if (!event.altKey || event.ctrlKey || event.metaKey || (!up && event.key !== "ArrowDown")) {
    return false;
  }

  event.preventDefault();

  const target = up ? near?.up : near?.down;

  if (target) {
    move(target, up ? "before" : "after");
  }

  return true;
}

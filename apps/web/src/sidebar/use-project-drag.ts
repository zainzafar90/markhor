import type { DragEvent } from "react";

import type { DropPlace } from "./sidebar-sort.ts";

export const PROJECT_MIME = "application/x-markhor-project";

/* touch keeps long-press for the menu */
export function canDrag(): boolean {
  return (
    typeof window !== "undefined" && window.matchMedia("(hover: hover) and (pointer: fine)").matches
  );
}

function isProject(event: DragEvent<HTMLElement>): boolean {
  return event.dataTransfer.types.includes(PROJECT_MIME);
}

export function placeOf(event: DragEvent<HTMLElement>): DropPlace {
  const box = event.currentTarget.getBoundingClientRect();

  return event.clientY < box.top + box.height / 2 ? "before" : "after";
}

type DragProps = {
  draggable: true | undefined;
  onDragStart(event: DragEvent<HTMLElement>): void;
  onDragEnd(event: DragEvent<HTMLElement>): void;
  onDragOver(event: DragEvent<HTMLElement>): void;
  onDragLeave(event: DragEvent<HTMLElement>): void;
  onDrop(event: DragEvent<HTMLElement>): void;
};

/* data attributes: no re-render, no shift */
export function projectDragProps(
  key: string,
  onMove: (key: string, target: string, place: DropPlace) => void,
): DragProps {
  return {
    draggable: canDrag() ? true : undefined,
    onDragStart(event) {
      event.dataTransfer.setData(PROJECT_MIME, key);
      event.dataTransfer.effectAllowed = "move";
      event.currentTarget.dataset.dragging = "true";
    },
    onDragEnd(event) {
      delete event.currentTarget.dataset.dragging;
    },
    onDragOver(event) {
      if (isProject(event)) {
        event.preventDefault();
        event.currentTarget.dataset.drop = placeOf(event);
      }
    },
    onDragLeave(event) {
      delete event.currentTarget.dataset.drop;
    },
    onDrop(event) {
      const moved = event.dataTransfer.getData(PROJECT_MIME);
      const place = placeOf(event);

      delete event.currentTarget.dataset.drop;

      if (moved !== "") {
        event.preventDefault();
        onMove(moved, key, place);
      }
    },
  };
}

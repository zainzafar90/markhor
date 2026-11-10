import type { DragEvent } from "react";

import { canDrag, placeOf, PROJECT_MIME } from "./use-project-drag.ts";
import type { DropPlace } from "./sidebar-sort.ts";

const SECTION_MIME = "application/x-markhor-section";

type SectionDrag = {
  onMoveSection(id: string, target: string, place: DropPlace): void;
  onAssign(projectKey: string, sectionId: string): void;
};

function kindOf(event: DragEvent<HTMLElement>): "section" | "project" | null {
  const { types } = event.dataTransfer;

  if (types.includes(SECTION_MIME)) {
    return "section";
  }

  return types.includes(PROJECT_MIME) ? "project" : null;
}

/* data attributes: no re-render, no shift */
export function sectionDragProps(id: string, on: SectionDrag) {
  return {
    draggable: canDrag() ? (true as const) : undefined,
    onDragStart(event: DragEvent<HTMLElement>) {
      event.dataTransfer.setData(SECTION_MIME, id);
      event.dataTransfer.effectAllowed = "move";
      event.currentTarget.dataset.dragging = "true";
    },
    onDragEnd(event: DragEvent<HTMLElement>) {
      delete event.currentTarget.dataset.dragging;
    },
    onDragOver(event: DragEvent<HTMLElement>) {
      const kind = kindOf(event);

      if (kind !== null) {
        event.preventDefault();
        event.currentTarget.dataset.drop = kind === "section" ? placeOf(event) : "into";
      }
    },
    onDragLeave(event: DragEvent<HTMLElement>) {
      delete event.currentTarget.dataset.drop;
    },
    onDrop(event: DragEvent<HTMLElement>) {
      const kind = kindOf(event);
      const place = placeOf(event);

      delete event.currentTarget.dataset.drop;

      if (kind === null) {
        return;
      }

      event.preventDefault();

      if (kind === "section") {
        on.onMoveSection(event.dataTransfer.getData(SECTION_MIME), id, place);
      } else {
        on.onAssign(event.dataTransfer.getData(PROJECT_MIME), id);
      }
    },
  };
}

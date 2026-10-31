import { useEffect, useState, type RefObject } from "react";

import type { DiagramResult } from "./rich-diagram-frame-types.ts";
import { diagramLimitReason } from "./rich-diagram-guard.ts";
import { diagramService } from "./rich-diagram-shared.ts";
import type { ThemeRead } from "../rich/rich-theme-read.ts";

const NEAR_MARGIN = "600px 0px";

export type DrawState =
  | { kind: "waiting" }
  | { kind: "drawing" }
  | { kind: "drawn"; svg: string; width: number | null }
  | { kind: "failed"; reason: string };

export function useNearViewport(ref: RefObject<Element | null>): boolean {
  const [near, setNear] = useState(false);

  useEffect(() => {
    const element = ref.current;

    if (element === null) {
      return;
    }

    const observer = new IntersectionObserver(
      (entries) => {
        setNear(entries.some((entry) => entry.isIntersecting));
      },
      { rootMargin: NEAR_MARGIN },
    );

    observer.observe(element);

    return () => observer.disconnect();
  }, [ref]);

  return near;
}

function stateOf(result: DiagramResult | undefined, enabled: boolean): DrawState {
  if (result?.kind === "drawn") {
    return { kind: "drawn", svg: result.svg, width: result.width };
  }

  if (result?.kind === "failed") {
    return { kind: "failed", reason: result.reason };
  }

  return enabled ? { kind: "drawing" } : { kind: "waiting" };
}

type Settled = { key: string; result: DiagramResult };

export function useDiagramDraw(source: string, theme: ThemeRead, enabled: boolean): DrawState {
  const [settled, setSettled] = useState<Settled | null>(null);
  const limit = diagramLimitReason(source);
  const ready = theme.kind === "ok" && limit === null;
  const service = diagramService();
  const key = theme.kind === "ok" ? `${theme.theme.signature}\u0000${source}` : "";
  const cached = theme.kind === "ok" ? service.peek(source, theme.theme) : undefined;

  useEffect(() => {
    if (!enabled || theme.kind !== "ok" || limit !== null || cached !== undefined) {
      return;
    }

    const drawing = service.draw(source, theme.theme);
    let live = true;

    void drawing.result.then((result) => {
      if (live && result.kind !== "cancelled") {
        setSettled({ key, result });
      }
    });

    return () => {
      live = false;
      drawing.cancel();
    };
  }, [enabled, theme, limit, cached, service, source, key]);

  if (!enabled && settled !== null) {
    setSettled(null);
  }

  if (theme.kind === "failed") {
    return { kind: "failed", reason: theme.reason };
  }

  if (limit !== null) {
    return { kind: "failed", reason: limit };
  }

  if (!enabled) {
    return { kind: "waiting" };
  }

  return stateOf(cached ?? (ready && settled?.key === key ? settled.result : undefined), enabled);
}

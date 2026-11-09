import { useCallback, useEffect, useRef, useState } from "react";

import { failureMessage } from "../api/markhor-api.ts";
import type { ApiResult } from "../api/api-result.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { AppSession } from "../app/app-session.ts";
import type { PreviewSlot } from "../contract/workspace/preview-contract.ts";
import type { OkReply } from "../contract/conversation/reply-contract.ts";
import { mockFrameUrl } from "../mock/mock-preview-frame.ts";
import type { PreviewView } from "./preview-view.ts";
import { openOutcome } from "./preview-outcome.ts";
import { previewFrameUrl } from "./preview-frame-url.ts";
import { confirmHeld, openReusing } from "./preview-slot-reuse.ts";

/* fresh: skip slot reuse */
export type OpenRequest = { port: number; confirmed: boolean; path: string; fresh?: boolean };

export type PreviewViewControls = {
  view: PreviewView;
  open(request: OpenRequest): void;
  fail(message: string): void;
  reopen(path: string): void;
  /* the frame moved itself */
  noteLocation(path: string): void;
  close(): void;
  freshTabUrl(): Promise<string | null>;
};

export function usePreviewView(conversationId: string): PreviewViewControls {
  const session = useAppSession();
  const [view, setView] = useState<PreviewView>({ kind: "idle" });
  const turn = useRef(0);
  const slot = useRef<PreviewSlot | null>(null);
  /* by port: switching back skips open */
  const opened = useRef(new Map<number, PreviewSlot>());

  const signIn = useCallback(
    async (target: PreviewSlot, path: string): Promise<PreviewView> => {
      const ticket = await session.api.previewTicket(conversationId, target.slot, { path });

      if (ticket.kind !== "ok") {
        return { kind: "failed", message: failureMessage(ticket, session.reportUnauthorized) };
      }

      const mocked = import.meta.env.DEV ? mockFrameUrl(session.environment.key) : null;
      const framed = mocked ?? previewFrameUrl(window.location, ticket.value);

      return framed.kind === "ok"
        ? { kind: "open", slot: target, frame: framed.url, path, shown: Date.now() }
        : { kind: "failed", message: framed.reason };
    },
    [conversationId, session],
  );

  const open = useCallback(
    (request: OpenRequest) => {
      const mine = ++turn.current;

      setView({ kind: "opening", port: request.port });
      void (async () => {
        const openFresh = async (): Promise<PreviewView> => {
          const body = { port: request.port, confirmed: request.confirmed };
          const outcome = openOutcome(await session.api.openPreview(conversationId, body));

          return settle(outcome, request, signIn);
        };
        const remembered =
          request.fresh === true ? null : (opened.current.get(request.port) ?? null);
        const held = await confirmHeld(remembered, () => liveSlots(session, conversationId));

        if (remembered !== null && held === null) {
          opened.current.delete(request.port);
        }

        const next = await openReusing<PreviewView>({
          held,
          port: request.port,
          fresh: request.fresh === true,
          signIn: (reused) => signIn(reused, request.path),
          openFresh,
        });

        if (mine === turn.current) {
          if (next.kind === "open") {
            slot.current = next.slot;
            opened.current.set(request.port, next.slot);
          }

          setView(next);
        }
      })();
    },
    [conversationId, session, signIn],
  );

  const fail = useCallback((message: string) => {
    turn.current += 1;
    setView({ kind: "failed", message });
  }, []);

  const reopen = useCallback(
    (path: string) => {
      const current = slot.current;

      if (current === null) {
        return;
      }

      const mine = ++turn.current;

      void signIn(current, path).then((next) => {
        if (mine === turn.current) {
          setView(next);
        }
      });
    },
    [signIn],
  );

  const noteLocation = useCallback((path: string) => {
    setView((current) =>
      current.kind === "open" && current.path !== path ? { ...current, path } : current,
    );
  }, []);

  const close = useCallback(() => {
    const held = [...opened.current.values()];

    turn.current += 1;
    slot.current = null;
    opened.current.clear();
    setView({ kind: "idle" });

    for (const each of held) {
      void closeSlot(session.api.closePreview(conversationId, each.slot));
    }
  }, [conversationId, session]);

  useEffect(
    () => () => {
      const held = opened.current;

      for (const each of held.values()) {
        void closeSlot(session.api.closePreview(conversationId, each.slot));
      }

      held.clear();
    },
    [conversationId, session],
  );

  const freshTabUrl = useCallback(async (): Promise<string | null> => {
    const current = slot.current;
    const shown = view.kind === "open" ? view.path : "/";
    const next = current === null ? null : await signIn(current, shown);

    return next?.kind === "open" ? next.frame : null;
  }, [signIn, view]);

  return { view, open, fail, reopen, noteLocation, close, freshTabUrl };
}

async function settle(
  outcome: ReturnType<typeof openOutcome>,
  request: OpenRequest,
  signIn: (slot: PreviewSlot, path: string) => Promise<PreviewView>,
): Promise<PreviewView> {
  switch (outcome.kind) {
    case "open":
      return signIn(outcome.slot, request.path);
    case "confirm":
      return { kind: "confirm", port: request.port, path: request.path };
    case "off":
      return { kind: "off" };
    case "failed":
      return { kind: "failed", message: outcome.message };
  }
}

async function liveSlots(session: AppSession, id: string): Promise<PreviewSlot[] | null> {
  const listed = await session.api.listPreviewSlots(id);

  return listed.kind === "ok" ? listed.value.slots : null;
}

async function closeSlot(call: Promise<ApiResult<OkReply>>): Promise<void> {
  const result = await call;

  if (result.kind !== "ok") {
    console.warn("markhor: preview slot not closed; the server will close it when idle");
  }
}

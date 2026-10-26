import { useCallback, useEffect, useRef, useState } from "react";

import { failureMessage, type ApiResult } from "../api/zenro-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { PreviewSlot } from "../contract/preview-contract.ts";
import type { OkReply } from "../contract/reply-contract.ts";
import { mockFrameUrl } from "../mock/mock-preview-frame.ts";
import { openOutcome } from "./preview-outcome.ts";
import { previewFrameUrl } from "./preview-frame-url.ts";

export type PreviewView =
  | { kind: "idle" }
  | { kind: "opening"; port: number }
  | { kind: "confirm"; port: number; path: string }
  | { kind: "open"; slot: PreviewSlot; frame: string; path: string; shown: number }
  | { kind: "off" }
  | { kind: "failed"; message: string };

export type OpenRequest = { port: number; confirmed: boolean; path: string };

export type PreviewViewControls = {
  view: PreviewView;
  open(request: OpenRequest): void;
  fail(message: string): void;
  reopen(path: string): void;
  close(): void;
  freshTabUrl(): Promise<string | null>;
};

/* one preview per pane: its slot, its frame address and the calls that change them */
export function usePreviewView(conversationId: string): PreviewViewControls {
  const session = useAppSession();
  const [view, setView] = useState<PreviewView>({ kind: "idle" });
  const turn = useRef(0);
  const slot = useRef<PreviewSlot | null>(null);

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
        const body = { port: request.port, confirmed: request.confirmed };
        const outcome = openOutcome(await session.api.openPreview(conversationId, body));
        const next = await settle(outcome, request, signIn);

        if (mine === turn.current) {
          slot.current = next.kind === "open" ? next.slot : slot.current;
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

  const close = useCallback(() => {
    const current = slot.current;

    turn.current += 1;
    slot.current = null;
    setView({ kind: "idle" });

    if (current !== null) {
      void closeSlot(session.api.closePreview(conversationId, current.slot));
    }
  }, [conversationId, session]);

  /* the pane leaving frees the slot at once */
  useEffect(
    () => () => {
      const current = slot.current;

      if (current !== null) {
        void closeSlot(session.api.closePreview(conversationId, current.slot));
      }
    },
    [conversationId, session],
  );

  const freshTabUrl = useCallback(async (): Promise<string | null> => {
    const current = slot.current;
    const shown = view.kind === "open" ? view.path : "/";
    const next = current === null ? null : await signIn(current, shown);

    return next?.kind === "open" ? next.frame : null;
  }, [signIn, view]);

  return { view, open, fail, reopen, close, freshTabUrl };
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

async function closeSlot(call: Promise<ApiResult<OkReply>>): Promise<void> {
  const result = await call;

  if (result.kind !== "ok") {
    console.warn("zenro: preview slot not closed; the server will close it when idle");
  }
}

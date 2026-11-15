import { useEffect, useRef, useState } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import { describeFailure } from "../../api/markhor-api.ts";
import { pageLinkAt, readyState, type PageLinkState, type Settled } from "./page-link-state.ts";
import { grantHitCap, planRenewal, remintDelayMs } from "./page-renew-plan.ts";

/* a renewal that could not reach the server */
const RETRY_MS = 15_000;

/* rate-limited mints before the failure shows */
const MAX_REMINT_WAITS = 4;

type Renewed = { linkId: string; deadline: number; atCap: boolean };

export function usePageLink(
  conversationId: string,
  path: string,
  enabled: boolean,
  keepAlive: boolean,
): { state: PageLinkState; remint(): void } {
  const { api } = useAppSession();
  const [settled, setSettled] = useState<Settled | null>(null);
  const [renewed, setRenewed] = useState<Renewed | null>(null);
  const [attempt, setAttempt] = useState(0);
  const waits = useRef(0);
  const key = enabled ? JSON.stringify([conversationId, path, attempt]) : null;
  const state = pageLinkAt(key, settled);
  const linkId = state.kind === "ready" ? state.link.linkId : null;
  const minted = state.kind === "ready" ? state.deadline : 0;
  const deadline = renewed?.linkId === linkId ? renewed.deadline : minted;
  const atCap = renewed?.linkId === linkId && renewed.atCap;

  useEffect(() => {
    if (key === null) {
      return undefined;
    }

    let live = true;
    let timer: ReturnType<typeof setTimeout> | undefined;

    void api.openPage(conversationId, path).then((result) => {
      if (!live) {
        return;
      }

      const delay = waits.current < MAX_REMINT_WAITS ? remintDelayMs(result, waits.current) : null;

      if (delay !== null) {
        waits.current += 1;
        timer = setTimeout(() => setAttempt((count) => count + 1), delay);
        return;
      }

      waits.current = 0;
      setSettled({
        key,
        value:
          result.kind === "ok"
            ? readyState(result.value)
            : { kind: "failed", message: describeFailure(result) },
      });
    });

    return () => {
      live = false;
      clearTimeout(timer);
    };
  }, [api, conversationId, path, key]);

  useEffect(() => {
    if (!keepAlive || linkId === null) {
      return undefined;
    }

    let timer: ReturnType<typeof setTimeout> | undefined;
    let live = true;

    const step = (): void => {
      clearTimeout(timer);

      const plan = planRenewal({
        nowMs: Date.now(),
        deadlineMs: deadline,
        visible: document.visibilityState === "visible",
        atCap,
      });

      if (plan.kind === "wait") {
        timer = setTimeout(step, plan.ms);
      } else if (plan.kind === "remint") {
        setAttempt((count) => count + 1);
      } else if (plan.kind === "renew") {
        void api.renewPage(linkId).then((result) => {
          if (!live) {
            return;
          }

          if (result.kind === "ok") {
            setRenewed({
              linkId,
              deadline: Date.now() + result.value * 1_000,
              atCap: grantHitCap(result.value),
            });
          } else if (result.kind === "rejected") {
            setAttempt((count) => count + 1);
          } else {
            timer = setTimeout(step, RETRY_MS);
          }
        });
      }
    };

    step();
    document.addEventListener("visibilitychange", step);

    return () => {
      live = false;
      clearTimeout(timer);
      document.removeEventListener("visibilitychange", step);
    };
  }, [api, keepAlive, linkId, deadline, atCap]);

  return { state, remint: () => setAttempt((count) => count + 1) };
}

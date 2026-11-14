import { useEffect, useState } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import { describeFailure } from "../../api/markhor-api.ts";
import { pageLinkAt, readyState, type PageLinkState, type Settled } from "./page-link-state.ts";
import { planRenewal } from "./page-renew-plan.ts";

/* a renewal that could not reach the server */
const RETRY_MS = 15_000;

type Renewed = { linkId: string; deadline: number };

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
  const key = enabled ? JSON.stringify([conversationId, path, attempt]) : null;
  const state = pageLinkAt(key, settled);
  const linkId = state.kind === "ready" ? state.link.linkId : null;
  const minted = state.kind === "ready" ? state.deadline : 0;
  const deadline = renewed?.linkId === linkId ? renewed.deadline : minted;

  useEffect(() => {
    if (key === null) {
      return undefined;
    }

    let live = true;

    void api.openPage(conversationId, path).then((result) => {
      if (live) {
        setSettled({
          key,
          value:
            result.kind === "ok"
              ? readyState(result.value)
              : { kind: "failed", message: describeFailure(result) },
        });
      }
    });

    return () => {
      live = false;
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

      const plan = planRenewal(Date.now(), deadline, document.visibilityState === "visible");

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
            setRenewed({ linkId, deadline: Date.now() + result.value * 1_000 });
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
  }, [api, keepAlive, linkId, deadline]);

  return { state, remint: () => setAttempt((count) => count + 1) };
}

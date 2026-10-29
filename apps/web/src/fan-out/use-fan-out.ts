import { useReducer } from "react";

import { useAppSession, useSyncSnapshot } from "../app/app-context.tsx";
import type { ConversationSummary } from "../contract/conversation-contract.ts";
import type { Harness } from "../contract/harness-contract.ts";
import type { ChatControls } from "../controls/use-chat-controls.ts";
import type { ChatModel } from "../models/use-chat-model.ts";
import { useBlockOrder, useTranscriptPhase } from "../transcript/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { checkFanOut, type FanOutCheck } from "./fan-out-rules.ts";
import { buildGroupRequest, newFanOutIds } from "./fan-out-request.ts";
import type { FanOutPayload, FanOutSender } from "./fan-out-sender.ts";
import { partnerTarget, targetFromChat, type FanOutTarget } from "./fan-out-target.ts";
import { OFF, planReducer } from "./fan-out-targets.ts";
import { useFanOutBase, type FanOutBase } from "./use-fan-out-base.ts";
import { useFanOutSend, type FanOutSendControls } from "./use-fan-out-send.ts";

/* target 0 is the open chat; its model and effort stay editable */
export type FanOutFirst = {
  target: FanOutTarget;
  chooseModel(model: string): void;
  chooseEffort(effort: string): void;
};

export type FanOut = {
  available: boolean;
  projectId: string | null;
  on: boolean;
  targets: FanOutTarget[];
  others: FanOutTarget[];
  check: FanOutCheck;
  first: FanOutFirst | null;
  send: FanOutSendControls;
  base: FanOutBase;
  sender: FanOutSender;
  start(): void;
  stop(): void;
  add(target: FanOutTarget): void;
  addPartner(): void;
  change(index: number, patch: Partial<FanOutTarget>): void;
  remove(index: number): void;
};

export type FanOutInput = {
  store: TranscriptStore;
  conversationId: string;
  harness: Harness | null;
  chat: ChatModel;
  controls: ChatControls;
  summary: ConversationSummary | null;
};

export function useFanOut(input: FanOutInput): FanOut {
  const { store, harness, chat, controls, summary } = input;
  const session = useAppSession();
  const { environment } = useSyncSnapshot();
  const [plan, dispatch] = useReducer(planReducer, OFF);
  const blocks = useBlockOrder(store).length;
  const phase = useTranscriptPhase(store);
  const send = useFanOutSend(session, input.conversationId);
  const first =
    harness === null ? null : targetFromChat(harness, chat.shown, controls.effort.shown);
  const available =
    blocks === 0 &&
    phase.kind === "ready" &&
    first !== null &&
    summary !== null &&
    environment !== null;
  const on = available && plan.on;
  const others = on ? plan.others : [];
  const targets = first === null ? [] : [first, ...others];
  const place = {
    projectId: summary?.project_id ?? null,
    worktree: (summary?.worktree_id ?? null) !== null,
  };
  const check = checkFanOut(targets, place);
  const inWorktree = on && check.kind === "ok" && check.placement === "worktree";
  const base = useFanOutBase(session, place.projectId, summary?.worktree_id ?? null, inWorktree);

  const baseBlock = inWorktree ? base.blocked : null;
  const sendBlock = on && check.kind === "blocked" ? check.message : baseBlock;

  function submit(payload: FanOutPayload, onSent: () => void): void {
    if (check.kind !== "ok" || baseBlock !== null) {
      return;
    }

    const request = buildGroupRequest(newFanOutIds(input.conversationId, targets.length), {
      text: payload.text,
      projectId: place.projectId,
      placement: check.placement,
      targets,
      attachments: payload.attachments,
      imagesAsFiles: payload.imagesAsFiles,
      base: base.value,
    });

    send.begin(request, () => {
      onSent();
      dispatch({ kind: "stop" });
    });
  }

  return {
    available,
    projectId: place.projectId,
    on,
    targets,
    others,
    check,
    first:
      first === null
        ? null
        : { target: first, chooseModel: chat.choose, chooseEffort: controls.effort.choose },
    send,
    base,
    sender: {
      armed: on,
      blocked: sendBlock,
      sending: send.state.kind === "sending",
      send: submit,
    },
    start() {
      if (first !== null) {
        dispatch({
          kind: "start",
          target: partnerTarget(first.harness, environment?.harnesses ?? []),
        });
      }
    },
    addPartner() {
      if (first !== null) {
        dispatch({
          kind: "add",
          target: partnerTarget(first.harness, environment?.harnesses ?? []),
        });
      }
    },
    stop: () => dispatch({ kind: "stop" }),
    add: (target) => dispatch({ kind: "add", target }),
    change: (index, patch) => dispatch({ kind: "change", index, patch }),
    remove: (index) => dispatch({ kind: "remove", index }),
  };
}

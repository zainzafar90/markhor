import { useReducer } from "react";

import { useAppSession, useSyncSnapshot } from "../app/app-context.tsx";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { ChatControls } from "../controls/use-chat-controls.ts";
import type { ChatModel } from "../models/use-chat-model.ts";
import { useBlockOrder, useTranscriptPhase } from "../transcript/view/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { checkChatGroup, openSeatRefusal, type ChatGroupCheck } from "./chat-group-rules.ts";
import { buildGroupRequest, newChatGroupIds } from "./chat-group-request.ts";
import type { ChatGroupPayload, ChatGroupSender } from "./chat-group-sender.ts";
import { agentKeys } from "../harness/harness-choice.ts";
import {
  partnerTarget,
  targetFromChat,
  targetKey,
  type ChatGroupTarget,
} from "./chat-group-target.ts";
import { OFF, planReducer, type OpenSeat } from "./chat-group-targets.ts";
import { useChatGroupBase, type ChatGroupBase } from "./use-chat-group-base.ts";
import { useChatGroupSend, type ChatGroupSendControls } from "./use-chat-group-send.ts";

/* target 0 is open chat; model/effort editable */
type ChatGroupFirst = {
  target: ChatGroupTarget;
  chooseModel(model: string): void;
  chooseEffort(effort: string): void;
};

export type ChatGroup = {
  available: boolean;
  projectId: string | null;
  on: boolean;
  targets: ChatGroupTarget[];
  others: ChatGroupTarget[];
  open: OpenSeat;
  check: ChatGroupCheck;
  first: ChatGroupFirst | null;
  send: ChatGroupSendControls;
  base: ChatGroupBase;
  sender: ChatGroupSender;
  start(): void;
  stop(): void;
  add(target: ChatGroupTarget): void;
  addPartner(): void;
  change(index: number, patch: Partial<ChatGroupTarget>): void;
  replace(index: number, target: ChatGroupTarget): void;
  remove(index: number): void;
  leaveOpen(): void;
  joinOpen(): void;
};

type ChatGroupInput = {
  store: TranscriptStore;
  conversationId: string;
  harness: Harness | null;
  chat: ChatModel;
  controls: ChatControls;
  summary: ConversationSummary | null;
};

function groupTargets(
  first: ChatGroupTarget | null,
  others: ChatGroupTarget[],
  open: OpenSeat,
): ChatGroupTarget[] {
  if (first === null) {
    return [];
  }

  return open === "in" ? [first, ...others] : others;
}

export function useChatGroup(input: ChatGroupInput): ChatGroup {
  const { store, harness, chat, controls, summary } = input;
  const session = useAppSession();
  const { environment } = useSyncSnapshot();
  const [plan, dispatch] = useReducer(planReducer, OFF);
  const blocks = useBlockOrder(store).length;
  const phase = useTranscriptPhase(store);
  const send = useChatGroupSend(session, input.conversationId);
  const first =
    harness === null
      ? null
      : targetFromChat(harness, chat.shown, controls.effort.shown, summary?.acp_agent);
  const partner =
    first === null
      ? null
      : partnerTarget(
          targetKey(first),
          agentKeys(environment?.harnesses ?? [], environment?.acp_agents ?? []),
        );
  const available =
    blocks === 0 &&
    phase.kind === "ready" &&
    first !== null &&
    summary !== null &&
    environment !== null;
  const on = available && plan.on;
  const others = on ? plan.others : [];
  const open: OpenSeat = on ? plan.open : "in";
  const targets = groupTargets(first, others, open);
  const place = {
    projectId: summary?.project_id ?? null,
    worktree: (summary?.worktree_id ?? null) !== null,
  };
  const check = checkChatGroup(targets, place);
  const inWorktree = on && check.kind === "ok" && check.placement === "worktree";
  const base = useChatGroupBase(session, place.projectId, summary?.worktree_id ?? null, inWorktree);

  const baseBlock = inWorktree ? base.blocked : null;
  const sendBlock = on && check.kind === "blocked" ? check.message : baseBlock;

  function submit(payload: ChatGroupPayload, onSent: () => void): void {
    if (check.kind !== "ok" || baseBlock !== null) {
      return;
    }

    const request = buildGroupRequest(
      newChatGroupIds(open === "in" ? input.conversationId : null, targets.length),
      {
        text: payload.text,
        projectId: place.projectId,
        placement: check.placement,
        targets,
        attachments: payload.attachments,
        imagesAsFiles: payload.imagesAsFiles,
        base: base.value,
      },
    );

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
    open,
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
      refuse: (payload) => openSeatRefusal(open, payload.attachments.length),
      send: submit,
    },
    start() {
      if (partner !== null) {
        dispatch({ kind: "start", target: partner });
      }
    },
    addPartner() {
      if (partner !== null) {
        dispatch({ kind: "add", target: partner });
      }
    },
    stop: () => dispatch({ kind: "stop" }),
    add: (target) => dispatch({ kind: "add", target }),
    change: (index, patch) => dispatch({ kind: "change", index, patch }),
    replace: (index, target) => dispatch({ kind: "replace", index, target }),
    remove: (index) => dispatch({ kind: "remove", index }),
    leaveOpen: () => dispatch({ kind: "leave-open" }),
    joinOpen: () => dispatch({ kind: "join-open" }),
  };
}

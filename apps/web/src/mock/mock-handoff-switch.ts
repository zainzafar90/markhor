import { uuidV7 } from "../api/uuid-v7.ts";
import type { ApiResult } from "../api/api-result.ts";
import type {
  AgentRef,
  AgentSwitched,
  PendingSwitch,
  SwitchAgentReply,
  SwitchAgentRequest,
} from "../contract/transfer/handoff-contract.ts";
import type { ErrorCode } from "../contract/conversation/reply-contract.ts";
import { agentName } from "../handoff/handoff-agent-label.ts";
import { WAIT_FOR_TURN } from "../handoff/handoff-pick-reason.ts";
import { modelIdProblem } from "../models/model-choices.ts";
import { hasPendingMockApproval } from "./mock-approval.ts";
import { accountProblem, runKey, sameMockAgent } from "./mock-handoff-account.ts";
import { carryMockControls } from "./mock-handoff-controls.ts";
import { emit, type MockConversation, type MockJournal } from "./mock-journal.ts";
import { hasPendingMockQuestion } from "./mock-question.ts";
import { ok, rejection } from "./mock-reply.ts";
import { newestUserOrdinal } from "./mock-rewind-turns.ts";

const STALE = "This chat changed. Pick the agent again.";

function currentRef(chat: MockConversation): AgentRef {
  return {
    harness: chat.harness,
    model: chat.defaultModel,
    ...(chat.account === undefined ? {} : { account: chat.account }),
  };
}

function isBusy(journal: MockJournal, chat: MockConversation): boolean {
  return (
    chat.activeRun !== null ||
    hasPendingMockApproval(journal, chat.id) ||
    hasPendingMockQuestion(journal, chat.id)
  );
}

function problemOf(
  journal: MockJournal,
  chat: MockConversation,
  body: SwitchAgentRequest,
): { code: ErrorCode; message: string } | null {
  if (!journal.harnesses.includes(body.harness)) {
    return { code: "unsupported", message: `${body.harness} is not enabled on this server` };
  }

  if (body.fresh && !sameMockAgent(body, chat)) {
    return { code: "invalid", message: "a fresh session needs the agent the chat is on" };
  }

  const account = accountProblem(journal, body);

  if (account) {
    return account;
  }

  const model = body.model === undefined ? null : modelIdProblem(body.model);

  return model === null ? null : { code: "invalid", message: model };
}

function switchedOf(chat: MockConversation, resumes: boolean): AgentSwitched {
  return {
    agent: currentRef(chat),
    controls: chat.controls,
    session: {
      native_session_id: uuidV7(),
      resume_session_id: resumes ? uuidV7() : null,
    },
    pending: chat.pendingSwitch ?? null,
  };
}

function write(journal: MockJournal, chat: MockConversation, data: AgentSwitched): void {
  emit(
    journal,
    chat,
    { runId: null, commandId: null },
    { type: "conversation.agent_switched", data },
  );
}

function undo(journal: MockJournal, chat: MockConversation, pending: PendingSwitch): void {
  chat.harness = pending.from.harness;
  chat.account = pending.from.account;
  chat.defaultModel = pending.from.model;
  chat.controls = pending.from_controls;
  delete chat.pendingSwitch;
  write(journal, chat, switchedOf(chat, false));
}

function begin(journal: MockJournal, chat: MockConversation, body: SwitchAgentRequest): void {
  const before = chat.pendingSwitch;
  const from = before?.from ?? currentRef(chat);
  const fromControls = before?.from_controls ?? chat.controls;
  const resumes = !body.fresh && chat.agentRuns?.[runKey(body)] !== undefined;
  const target = agentName({ harness: body.harness }, []);
  const carried = carryMockControls(fromControls, body.harness, target, body.effort ?? null);
  const pending: PendingSwitch = {
    from,
    from_controls: fromControls,
    kind: body.fresh ? "fresh" : "switched",
    resumes,
    ...(carried.note === undefined ? {} : { mode_note: carried.note }),
  };

  chat.harness = body.harness;
  chat.account = body.account;
  chat.defaultModel = body.model ?? "default";
  chat.controls = carried.controls;
  chat.pendingSwitch = pending;
  write(journal, chat, switchedOf(chat, resumes));
}

function reply(journal: MockJournal, chat: MockConversation, changed: boolean) {
  return ok<SwitchAgentReply>(200, {
    environment_id: journal.environmentId,
    changed,
    switched: switchedOf(chat, chat.pendingSwitch?.resumes ?? false),
  });
}

export function switchMockAgent(
  journal: MockJournal,
  chatId: string,
  body: SwitchAgentRequest,
): ApiResult<SwitchAgentReply> {
  const chat = journal.conversations.get(chatId);

  if (!chat) {
    return rejection(journal, "not_found", "conversation not found");
  }

  if (isBusy(journal, chat)) {
    return rejection(journal, "switch_running", WAIT_FOR_TURN);
  }

  const moved = body.expected_agent !== undefined && !sameMockAgent(body.expected_agent, chat);

  if (moved || body.last_ordinal !== newestUserOrdinal(chat)) {
    return rejection(journal, "switch_stale", STALE);
  }

  const problem = problemOf(journal, chat, body);

  if (problem) {
    return rejection(journal, problem.code, problem.message);
  }

  const pending = chat.pendingSwitch;
  const original = pending?.from ?? currentRef(chat);

  if (pending && !body.fresh && sameMockAgent(body, original)) {
    undo(journal, chat, pending);
    return reply(journal, chat, true);
  }

  const already = body.fresh ? pending?.kind === "fresh" : sameMockAgent(body, chat);

  if (already) {
    return reply(journal, chat, false);
  }

  begin(journal, chat, body);

  return reply(journal, chat, true);
}

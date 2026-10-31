import { textBlockId } from "../contract/run/block-ids.ts";
import type { SubmitCommand } from "../contract/run/command-contract.ts";
import { COMPACT_COMMAND } from "../contract/conversation/context-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { ErrorCode } from "../contract/conversation/reply-contract.ts";
import { emit, type MockCommand, type MockConversation, type MockJournal } from "./mock-journal.ts";
import type { MockStep } from "./mock-run-script.ts";

/* mock OpenCode keeps its queue-only behaviour */
export function mockSteerHarnesses(harnesses: readonly Harness[]): Harness[] {
  return harnesses.filter((harness) => harness !== "opencode");
}

/* the agent takes a steer at its next step */
const DELIVER_AFTER_MS = 700;

export function rejectSteer(
  journal: MockJournal,
  conversation: MockConversation,
  body: Pick<SubmitCommand, "text" | "expected_run_id"> & { attachments?: readonly unknown[] },
): { code: ErrorCode; message: string } | null {
  const run = conversation.activeRun;
  const running = run ? journal.commands.get(run.commandId) : undefined;

  if ((body.attachments ?? []).length > 0 || body.text.trim() === "") {
    return { code: "invalid", message: "a steer is non-empty text with no attachments" };
  }

  if (body.text.trim() === COMPACT_COMMAND) {
    return { code: "invalid", message: "/compact needs its own turn" };
  }

  if (!run || running?.status !== "running" || run.runId !== body.expected_run_id) {
    return { code: "run_mismatch", message: "that run is not active" };
  }

  if (!mockSteerHarnesses(journal.harnesses).includes(conversation.harness)) {
    return { code: "unsupported", message: `${conversation.harness} cannot steer a live turn` };
  }

  if (running?.text.trim() === COMPACT_COMMAND) {
    return { code: "unsupported", message: "a compact turn cannot be steered" };
  }

  return null;
}

/* delivered into the run, or requeued once it ended */
export function scheduleMockSteer(
  journal: MockJournal,
  conversation: MockConversation,
  command: MockCommand,
  drain: (conversation: MockConversation) => void,
): void {
  const runId = conversation.activeRun?.runId ?? null;

  setTimeout(() => {
    const run = conversation.activeRun;
    const commandId = command.receipt.command_id;

    if (run && run.runId === runId) {
      command.status = "delivered";
      emit(journal, conversation, { runId, commandId }, { type: "run.steer_delivered", data: {} });
      run.steer(command.text);
      return;
    }

    command.status = "queued";
    emit(
      journal,
      conversation,
      { runId, commandId },
      { type: "command.requeued", data: { queue_position: 0 } },
    );
    conversation.queue.unshift(commandId);
    drain(conversation);
  }, DELIVER_AFTER_MS);
}

/* later text lands in a new block under the steer */
export function steerSteps(
  steps: MockStep[],
  from: number,
  runId: string,
  text: string,
  part: number,
): void {
  const blockId = textBlockId(runId, part);

  for (let index = from; index < steps.length; index += 1) {
    const step = steps[index];

    if (typeof step === "object" && step.type === "run.text") {
      steps[index] = { ...step, data: { ...step.data, block_id: blockId } };
    }
  }

  steps.splice(from, 0, {
    type: "run.text",
    data: { block_id: blockId, text: `Steering as asked: “${text.trim()}”.\n\n` },
  });
}

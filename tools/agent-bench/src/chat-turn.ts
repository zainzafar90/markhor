import { answerQuestions, decideApproval } from "./auto-answer.ts";
import { commandId } from "./bench-ids.ts";
import type { ChatState, TurnState } from "./run-state.ts";
import { markhorCall, MarkhorApiError, type MarkhorServer } from "./markhor-client.ts";
import { dataString, type MarkhorEvent } from "./markhor-event.ts";
import { streamEvents } from "./markhor-stream.ts";

const INTERRUPT_GRACE_MS = 5 * 60_000;
const ENDS = ["completed", "failed", "interrupted"] as const;

export type TurnContext = {
  server: MarkhorServer;
  runId: string;
  capMs: number;
  save: (turn: TurnState) => Promise<void>;
};

export type TurnResult = { turn: TurnState; events: MarkhorEvent[]; text: string };

export class TurnInfraError extends Error {}

async function ignoreResolved(request: Promise<unknown>): Promise<void> {
  try {
    await request;
  } catch (error) {
    if (error instanceof MarkhorApiError && (error.status === 409 || error.status === 404)) {
      return;
    }

    throw error;
  }
}

async function answer(server: MarkhorServer, event: MarkhorEvent, cwd: string): Promise<void> {
  if (event.type === "run.approval_requested") {
    const id = dataString(event, "approval_id") ?? "";
    const decision = decideApproval(dataString(event, "summary") ?? "", cwd);

    await ignoreResolved(markhorCall(server, "POST", `/v1/approvals/${id}/decision`, { decision }));
  }

  if (event.type === "run.question_asked") {
    const id = dataString(event, "question_id") ?? "";
    const reply = answerQuestions(event.data["questions"]);

    await ignoreResolved(markhorCall(server, "POST", `/v1/questions/${id}/answer`, reply));
  }
}

function sendCommand(server: MarkhorServer, chat: ChatState, turn: TurnState) {
  return markhorCall(server, "POST", `/v1/conversations/${chat.conversationId}/commands`, {
    command_id: turn.commandId,
    kind: "queue_next",
    text: turn.text,
    settings: { model: null },
    expected_run_id: null,
    expected_environment_id: null,
  });
}

function sendInterrupt(server: MarkhorServer, chat: ChatState, turn: TurnState, id: string) {
  return markhorCall(server, "POST", `/v1/conversations/${chat.conversationId}/commands`, {
    command_id: id,
    kind: "interrupt",
    text: "",
    settings: { model: null },
    expected_run_id: turn.runId,
    expected_environment_id: null,
  });
}

function endStatus(event: MarkhorEvent): TurnState["end"] {
  const status = dataString(event, "status");

  return ENDS.find((end) => end === status) ?? "failed";
}

/* sends the turn, answers prompts, waits for its run to end */
export async function driveTurn(
  context: TurnContext,
  chat: ChatState,
  index: number,
): Promise<TurnResult> {
  const { server } = context;
  let turn = chat.turns[index];

  if (turn === undefined || chat.cwd === null) {
    throw new TurnInfraError(`chat ${chat.role} has no turn ${index} or no folder`);
  }

  await sendCommand(server, chat, turn);

  const controller = new AbortController();
  const events: MarkhorEvent[] = [];
  const texts: string[] = [];
  let failure: string | null = null;
  let timer: NodeJS.Timeout | undefined;

  const cap = async () => {
    if (turn === undefined || turn.runId === null) {
      failure = `turn ${index} of ${chat.role} never started within the cap`;
      controller.abort();
      return;
    }

    const interruptId = turn.interruptId ?? commandId(context.runId, chat.role, index, "interrupt");

    turn = { ...turn, interruptId, capped: true };
    await context.save(turn);
    await sendInterrupt(server, chat, turn, interruptId);
    timer = setTimeout(() => {
      failure = `run ${turn?.runId} did not end ${INTERRUPT_GRACE_MS} ms after its interrupt`;
      controller.abort();
    }, INTERRUPT_GRACE_MS);
  };
  const arm = (ms: number) => {
    timer = setTimeout(() => {
      cap().catch((error: unknown) => {
        failure = `interrupt failed: ${String(error)}`;
        controller.abort();
      });
    }, ms);
  };

  arm(turn.capped ? 0 : Math.max(0, turn.sentAtMs + context.capMs - Date.now()));

  try {
    for await (const event of streamEvents(server, chat.afterSeq, controller.signal)) {
      if (event.conversationId !== chat.conversationId) {
        continue;
      }

      events.push(event);
      await answer(server, event, chat.cwd);

      if (event.commandId !== turn.commandId) {
        continue;
      }

      if (event.type === "run.started" && turn.runId === null) {
        turn = { ...turn, runId: event.runId };
        await context.save(turn);
      }

      if (event.type === "run.text") {
        texts.push(dataString(event, "text") ?? "");
      }

      if (event.type === "run.reconciled") {
        throw new TurnInfraError(`run reconciled: ${JSON.stringify(event.data)}`);
      }

      if (event.type === "run.ended") {
        turn = { ...turn, end: endStatus(event) };
        await context.save(turn);

        return { turn, events, text: texts.join("") };
      }
    }
  } catch (error) {
    if (failure !== null) {
      throw new TurnInfraError(failure);
    }

    throw error;
  } finally {
    clearTimeout(timer);
    controller.abort();
  }

  throw new TurnInfraError(failure ?? "event stream ended before the run did");
}

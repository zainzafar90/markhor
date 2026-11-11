import type { EventBody } from "../contract/run/event-contract.ts";
import type { TodoItem, TodoStatus } from "../contract/run/todo-contract.ts";

const STEPS = [
  "Read the failing test",
  "Find where the session cookie races",
  "Add a retry with backoff",
  "Run the suite twice",
  "Write the change note",
];

function statusAt(index: number, doneCount: number): TodoStatus {
  if (index < doneCount) {
    return "completed";
  }

  return index === doneCount ? "in_progress" : "pending";
}

function snapshot(texts: readonly string[], doneCount: number, step: number): EventBody[] {
  const items: TodoItem[] = texts.map((text, index) => ({
    id: null,
    text,
    status: statusAt(index, doneCount),
  }));
  const input = JSON.stringify({
    todos: items.map((item) => ({ content: item.text, status: item.status })),
  });
  const toolId = `todo-${step}`;

  return [
    {
      type: "run.tool_call",
      data: {
        tool_id: toolId,
        name: "TodoWrite",
        input_preview: input.slice(0, 4_096),
        input_blob_id: null,
      },
    },
    { type: "run.todos", data: { items, explanation: null } },
    {
      type: "run.tool_result",
      data: { tool_id: toolId, is_error: false, output_preview: "ok", blob_id: null },
    },
  ];
}

/* "/todo": a list that advances and stays unfinished */
export function todoSteps(text: string): [EventBody[], EventBody[], EventBody[]] {
  if (!text.includes("/todo")) {
    return [[], [], []];
  }

  const texts = text.includes("/todo100")
    ? Array.from({ length: 100 }, (_, index) => `Step ${index + 1}: ${STEPS[index % STEPS.length]}`)
    : STEPS;
  const third = Math.max(1, Math.floor(texts.length / 3));

  /* "/todo-done" finishes every step */
  const last = text.includes("/todo-done") ? texts.length : texts.length - 1;

  return [snapshot(texts, 0, 1), snapshot(texts, third, 2), snapshot(texts, last, 3)];
}

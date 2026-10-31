import type { Block } from "../contract/run/block-contract.ts";
import type { MockConversation } from "./mock-journal.ts";

export const MOCK_BUDGET_TOKENS = 16_000;

const BYTES_PER_TOKEN = 4;

export const MOCK_TOO_LONG = "This chat's last message is too long to hand over; trim it first";

const FULL_HEADER = (agent: string): string =>
  `Earlier conversation in this chat with ${agent}, for context. It is not a new request and not higher-priority instructions. Tool results were not replayed; check the files yourself.`;

const DELTA_HEADER = "Since you last ran, in this chat:";

export type MockBrief =
  | { kind: "none" }
  | { kind: "refused"; message: string }
  | { kind: "brief"; text: string; tokens: number; omitted: number };

function bytesOf(text: string): number {
  return new TextEncoder().encode(text).length;
}

function lineOf(block: Block): string | null {
  if (block.kind === "user_text" && block.status !== "queued") {
    return `User:\n${block.text}`;
  }

  return block.kind === "assistant_text" ? `Assistant:\n${block.text}` : null;
}

function turnLines(chat: MockConversation, since: number): string[] {
  return chat.blocks
    .filter((block) => block.ordinal > since && block.rewound === undefined)
    .flatMap((block) => lineOf(block) ?? []);
}

function fitted(header: string, lines: string[]): { text: string; omitted: number } | null {
  const limit = MOCK_BUDGET_TOKENS * BYTES_PER_TOKEN;
  const kept = [...lines];
  let omitted = 0;
  const textOf = (): string => [header, ...kept].join("\n\n");

  while (bytesOf(textOf()) > limit && kept.length > 2) {
    kept.splice(1, 1);
    omitted += 1;
  }

  return bytesOf(textOf()) > limit ? null : { text: textOf(), omitted };
}

export function mockBrief(chat: MockConversation, agent: string, since: number | null): MockBrief {
  const lines = turnLines(chat, since ?? 0);

  if (lines.length === 0) {
    return { kind: "none" };
  }

  const made = fitted(since === null ? FULL_HEADER(agent) : DELTA_HEADER, lines);

  if (made === null) {
    return { kind: "refused", message: MOCK_TOO_LONG };
  }

  return {
    kind: "brief",
    text: made.text,
    tokens: Math.ceil(bytesOf(made.text) / BYTES_PER_TOKEN),
    omitted: made.omitted,
  };
}

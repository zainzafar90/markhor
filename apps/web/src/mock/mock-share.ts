import type { ApiResult } from "../api/api-result.ts";
import type { Block } from "../contract/run/block-contract.ts";
import type { ShareExport, ShareItem, ShareRequest } from "../contract/transfer/share-contract.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { withoutSecrets } from "../errors/error-secrets.ts";
import type { ShareApi } from "../share/share-api.ts";
import type { MockConversation, MockJournal } from "./mock-journal.ts";
import { mockMarkdown } from "./mock-share-markdown.ts";
import { ok, rejection, type Run } from "./mock-reply.ts";

const PREVIEW_TURNS = 200;
const REDACTED = "[redacted]";

/* the server's share label for the fake agent */
const SHARE_LABEL = { ...HARNESS_LABEL, fake: "Fake agent" };

function visible(block: Block): boolean {
  if (block.rewound !== undefined) {
    return false;
  }

  if (block.kind === "user_text") {
    return !["queued", "cancelled", "steering"].includes(block.status);
  }

  return block.kind !== "approval" && block.kind !== "question";
}

function toolLine(block: Extract<Block, { kind: "tool" }>): string {
  const command = /"command"\s*:\s*"([^"]*)/.exec(block.input_preview)?.[1];
  const said = command === undefined ? `Used ${block.name}` : `Ran \`${command}\``;

  return block.is_error === true ? `${said} · failed` : said;
}

function localTime(stamp: string, offsetMinutes: number): string {
  const shifted = new Date(Date.parse(stamp) + offsetMinutes * 60_000);

  return shifted.toISOString().slice(0, 16).replace("T", " ");
}

function answerItem(block: Block, request: ShareRequest): ShareItem | null {
  const { include } = request;

  switch (block.kind) {
    case "assistant_text": {
      return { kind: "reply", text: block.text };
    }
    case "reasoning": {
      return include.thinking ? { kind: "thinking", text: block.text } : null;
    }
    case "tool": {
      const output = include.tool_output ? block.output_preview : null;

      return include.tools ? { kind: "tool", line: toolLine(block), output } : null;
    }
    default: {
      return null;
    }
  }
}

function noticeItem(block: Block): ShareItem | null {
  if (block.kind === "notice") {
    return { kind: "notice", text: block.text };
  }

  return block.kind === "fork_seam"
    ? { kind: "notice", text: `Forked from ${block.source_title}` }
    : null;
}

function userItem(block: Extract<Block, { kind: "user_text" }>, request: ShareRequest): ShareItem {
  const images = (block.attachments ?? []).filter((file) => file.kind === "image");

  return {
    kind: "user",
    time: block.sent_at === undefined ? null : localTime(block.sent_at, request.utc_offset_minutes),
    text: block.text,
    starred: request.include.bookmarks && block.bookmarked === true,
    attachments: request.include.images ? images.map((file) => file.name) : [],
  };
}

function inRange(blocks: readonly Block[], request: ShareRequest): Block[] {
  const shown = blocks.filter((block) => block.ordinal >= (request.from_ordinal ?? 0));
  const end = shown.find(
    (block) => block.kind === "user_text" && block.ordinal > (request.to_ordinal ?? Infinity),
  );

  return shown.filter((block) => block.ordinal < (end?.ordinal ?? Infinity));
}

function itemsOf(chat: MockConversation, request: ShareRequest): ShareItem[] {
  const agent = SHARE_LABEL[chat.harness];
  const sorted = chat.blocks
    .filter(visible)
    .toSorted((left, right) => left.ordinal - right.ordinal);
  const items: ShareItem[] = [];
  let header = false;

  for (const block of inRange(sorted, request)) {
    const answer = answerItem(block, request);

    if (block.kind === "user_text") {
      items.push(userItem(block, request));
      header = true;
    } else if (answer !== null) {
      items.push(
        ...(header ? [{ kind: "agent" as const, agent, model: chat.defaultModel }] : []),
        answer,
      );
      header = false;
    } else {
      items.push(...[noticeItem(block)].filter((item) => item !== null));
    }
  }

  return items;
}

function firstTurns(items: readonly ShareItem[], turns: number): ShareItem[] {
  let seen = 0;
  const cut = items.findIndex((item) => item.kind === "user" && ++seen > turns);

  return cut === -1 ? [...items] : items.slice(0, cut);
}

export function mockShareApi(journal: MockJournal, read: Run): ShareApi {
  let hidden = 0;
  const hide = (text: string): string => {
    const found = withoutSecrets(text).replaceAll("[hidden]", REDACTED);

    hidden += found.split(REDACTED).length - text.split(REDACTED).length;

    return found;
  };
  const redact = (item: ShareItem): ShareItem => {
    switch (item.kind) {
      case "user": {
        return { ...item, text: hide(item.text), attachments: item.attachments.map(hide) };
      }
      case "tool": {
        return {
          ...item,
          line: hide(item.line),
          output: item.output === null ? null : hide(item.output),
        };
      }
      case "agent": {
        return item;
      }
      default: {
        return { ...item, text: hide(item.text) };
      }
    }
  };

  return {
    shareImage: () => read(() => rejection(journal, "not_found", "the mock has no image bytes")),
    exportChat: (conversationId, request) =>
      read((): ApiResult<ShareExport> => {
        const chat = journal.conversations.get(conversationId);

        if (!chat) {
          return rejection(journal, "not_found", "conversation not found");
        }

        hidden = 0;

        const items = itemsOf(chat, request).map(redact);
        const title = hide(chat.title);
        const shown = request.preview ? firstTurns(items, PREVIEW_TURNS) : items;
        const turns = items.filter((item) => item.kind === "user").length;

        return ok(200, {
          environment_id: journal.environmentId,
          title,
          body:
            request.format === "markdown"
              ? { kind: "markdown", text: mockMarkdown(title, shown) }
              : { kind: "items", items: shown },
          hidden,
          turns,
          shown_turns: shown.filter((item) => item.kind === "user").length,
          bytes: new TextEncoder().encode(mockMarkdown(title, items)).length,
        });
      }),
  };
}

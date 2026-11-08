import { readBlock } from "../run/block-contract.ts";
import {
  readRewindPreview,
  readRewindPreviewRequest,
  readRewindRequest,
} from "./rewind-contract.ts";
import {
  readForkReply,
  readForkRequest,
  readRewindReply,
  readRewindStateReply,
  readRewindUndone,
  readUndoRewindRequest,
} from "./rewind-reply-contract.ts";

export const REWIND_READERS: Record<string, (value: unknown) => unknown> = {
  "rewind-preview-request.json": readRewindPreviewRequest,
  "reply-rewind-preview.json": readRewindPreview,
  "reply-rewind-preview-reasons.json": readRewindPreview,
  "reply-rewind-preview-unavailable.json": readRewindPreview,
  "reply-rewind-preview-not-applicable.json": readRewindPreview,
  "rewind-request.json": readRewindRequest,
  "rewind-request-chat-only.json": readRewindRequest,
  "reply-rewind.json": readRewindReply,
  "reply-rewind-state.json": readRewindStateReply,
  "reply-rewind-state-none.json": readRewindStateReply,
  "rewind-undo-request.json": readUndoRewindRequest,
  "reply-rewind-undone.json": readRewindUndone,
  "fork-request.json": readForkRequest,
  "reply-fork.json": readForkReply,
  "block-user-rewound.json": (value) => readBlock(value, "block"),
  "block-fork-seam.json": (value) => readBlock(value, "block"),
};

/* fields a client or server may omit */
export const REWIND_OPTIONAL: Record<string, readonly string[]> = {
  "reply-rewind-preview-not-applicable.json": ["not_applicable"],
  "reply-rewind-preview-reasons.json": ["reason"],
  "rewind-request.json": ["files"],
  "rewind-request-chat-only.json": ["files"],
  "block-user-rewound.json": ["rewound", "sent_at", "bookmarked", "attachments"],
  "block-fork-seam.json": ["rewound"],
  "event-conversation-rewound.json": ["single"],
  "event-conversation-forked.json": ["single"],
};

import { uuidV7 } from "../api/uuid-v7.ts";
import type { AttachmentRef } from "../contract/workspace/attachment-contract.ts";
import { userBlockId } from "../contract/run/block-ids.ts";
import type { MockApi } from "./mock-api.ts";
import { fillerTurns, seedConversation } from "./mock-seed.ts";

/* a gradient screenshot, drawn once in the browser */
async function drawImage(width: number, height: number): Promise<Blob | null> {
  if (typeof OffscreenCanvas === "undefined") {
    return null;
  }

  const canvas = new OffscreenCanvas(width, height);
  const context = canvas.getContext("2d");

  if (context === null) {
    return null;
  }

  const gradient = context.createLinearGradient(0, 0, width, height);

  gradient.addColorStop(0, "#0f6862");
  gradient.addColorStop(1, "#6cb0ff");
  context.fillStyle = gradient;
  context.fillRect(0, 0, width, height);
  context.fillStyle = "#ffffff";
  context.font = `${Math.round(height / 8)}px sans-serif`;
  context.fillText("markhor", width / 10, height / 2);
  return canvas.convertToBlob({ type: "image/jpeg", quality: 0.8 });
}

function ref(
  name: string,
  kind: "image" | "file",
  size: number,
  thumbnail: boolean,
): AttachmentRef {
  const image = kind === "image";

  return {
    attachment_id: uuidV7(),
    name,
    mime: image ? "image/jpeg" : "text/plain",
    kind,
    size,
    width: image ? 1440 : null,
    height: image ? 900 : null,
    thumbnail,
  };
}

/* one chat with files; one whose agent cannot steer */
export function seedAttachmentDemo(api: MockApi): void {
  const journal = api.server.journal;
  const chatId = seedConversation(api, "Screenshot review", fillerTurns(1));
  const shot = ref("screenshot.jpg", "image", 183_204, true);
  const imported = ref("imported-photo.png", "image", 51_200, true);
  const log = ref("build.log", "file", 12_288, false);
  const chat = journal.conversations.get(chatId);
  const commandId = uuidV7();

  chat?.blocks.push({
    block_id: userBlockId(commandId),
    ordinal: (chat.blocks.at(-1)?.ordinal ?? 0) + 1,
    command_id: commandId,
    run_id: null,
    kind: "user_text",
    text: "Why does the header wrap here?",
    status: "completed",
    recovery: null,
    attachments: [shot, imported, log],
  });
  chat?.positions.set(userBlockId(commandId), (chat.blocks.length ?? 1) - 1);
  seedConversation(api, "OpenCode chat (no steer)", fillerTurns(2), "opencode");

  void Promise.all([drawImage(1440, 900), drawImage(320, 200)]).then(([content, thumbnail]) => {
    if (content && thumbnail) {
      journal.uploads.set(shot.attachment_id, {
        conversationId: chatId,
        ref: { ...shot, size: content.size },
        parts: [content],
        received: content.size,
        state: "claimed",
        thumbnail,
      });
    }
  });
}

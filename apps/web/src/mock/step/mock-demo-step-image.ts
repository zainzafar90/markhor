import { uuidV7 } from "../../api/uuid-v7.ts";
import type { AttachmentRef } from "../../contract/workspace/attachment-contract.ts";
import { drawImage } from "../mock-demo-attachments.ts";
import type { MockApi } from "../mock-api.ts";

/* keeps what the agent saw */
export function keepStepImage(api: MockApi, conversationId: string, input: string): void {
  const journal = api.server.journal;
  const block = journal.conversations
    .get(conversationId)
    ?.blocks.find((each) => each.kind === "tool" && each.input_preview === input);

  if (block?.kind !== "tool") {
    throw new Error("mock seed: the screenshot step was not created");
  }

  const image: AttachmentRef = {
    attachment_id: uuidV7(),
    name: "tool-image-1.jpg",
    mime: "image/jpeg",
    kind: "image",
    size: 0,
    width: null,
    height: null,
    thumbnail: false,
  };

  block.images = [image];

  void drawImage(1440, 900).then((content) => {
    if (content) {
      journal.uploads.set(image.attachment_id, {
        conversationId,
        ref: { ...image, size: content.size },
        parts: [content],
        received: content.size,
        state: "claimed",
        thumbnail: null,
      });
    }
  });
}

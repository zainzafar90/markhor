import { uuidV7 } from "../../api/uuid-v7.ts";
import type { AttachmentRef } from "../../contract/workspace/attachment-contract.ts";
import type { MockApi } from "../mock-api.ts";
import { demoImages } from "../mock-demo-images.ts";
import { fileStore } from "../mock-file-store.ts";
import { seedConversation } from "../mock-seed.ts";

const SHOT_INPUT = '{"demo":"lightbox"}';

const SHOWN_PATHS = [
  { path: "shots/tall-page.png", width: 1280, height: 7000 },
  { path: "shots/small-icon.png", width: 100, height: 100 },
  { path: "shots/wide-banner.png", width: 2400, height: 700 },
];

/* label per 600px shows scroll position */
async function draw(
  width: number,
  height: number,
  label: string,
  type: string,
): Promise<Blob | null> {
  if (typeof OffscreenCanvas === "undefined") {
    return null;
  }

  const context = new OffscreenCanvas(width, height).getContext("2d");

  if (context === null) {
    return null;
  }

  const gradient = context.createLinearGradient(0, 0, width, height);

  gradient.addColorStop(0, "#0f6862");
  gradient.addColorStop(1, "#6cb0ff");
  context.fillStyle = gradient;
  context.fillRect(0, 0, width, height);
  context.fillStyle = "#ffffff";
  context.font = `${Math.max(12, Math.min(width / 8, 96))}px sans-serif`;

  for (let y = 0; y < height; y += 600) {
    context.fillText(`${label} ${y}`, width / 20, y + Math.min(height, 600) / 2);
  }

  return (context.canvas as OffscreenCanvas).convertToBlob({ type, quality: 0.8 });
}

function imageRef(name: string, width: number, height: number): AttachmentRef {
  return {
    attachment_id: uuidV7(),
    name,
    mime: "image/jpeg",
    kind: "image",
    size: 0,
    width,
    height,
    thumbnail: true,
  };
}

function keep(api: MockApi, chatId: string, ref: AttachmentRef, withThumb: boolean): void {
  const journal = api.server.journal;

  void Promise.all([
    draw(ref.width ?? 100, ref.height ?? 100, ref.name, "image/jpeg"),
    draw(240, Math.round((240 * (ref.height ?? 100)) / (ref.width ?? 100)), ref.name, "image/jpeg"),
  ]).then(([content, thumbnail]) => {
    if (content === null || thumbnail === null) {
      return;
    }

    journal.uploads.set(ref.attachment_id, {
      conversationId: chatId,
      ref: { ...ref, size: content.size },
      parts: [content],
      received: content.size,
      state: "claimed",
      thumbnail: withThumb ? thumbnail : null,
    });
  });
}

/* sent, kept and shown images in one chat */
export function seedLightboxDemo(api: MockApi): void {
  const shown = SHOWN_PATHS.map((file) => ({ path: file.path, size: 20_480, kind: "image" }));
  const chatId = seedConversation(api, "Image lightbox", [
    {
      prompt: "Compare these screens with the page.",
      reply: "The tall page repeats the header band; the banner is the widest.",
      tools: [
        {
          name: "mcp__pw__browser_take_screenshot",
          input: SHOT_INPUT,
          output: "Saved a screenshot",
        },
        {
          name: "mcp__markhor__show_file",
          input: JSON.stringify({ files: shown.map((file) => file.path) }),
          output: JSON.stringify({ files: shown, caption: "Tall page, icon and banner" }),
        },
      ],
    },
  ]);
  const chat = api.server.journal.conversations.get(chatId);
  const sent = [
    imageRef("small-photo.jpg", 100, 100),
    imageRef("wide-photo.jpg", 1600, 600),
    imageRef("screen-1.jpg", 1440, 900),
  ];
  const stepImage = imageRef("tool-image-1.jpg", 1280, 800);
  const prompt = chat?.blocks.find((block) => block.kind === "user_text");
  const step = chat?.blocks.find(
    (block) => block.kind === "tool" && block.input_preview === SHOT_INPUT,
  );

  if (prompt?.kind !== "user_text" || step?.kind !== "tool") {
    throw new Error("mock seed: the lightbox chat was not created");
  }

  prompt.attachments = sent;
  step.images = [stepImage];
  sent.forEach((ref) => keep(api, chatId, ref, true));
  keep(api, chatId, stepImage, false);
  fileStore(api.server.journal).listings.set(
    chatId,
    SHOWN_PATHS.map((file) => file.path),
  );

  for (const file of SHOWN_PATHS) {
    void draw(file.width, file.height, file.path, "image/png").then((blob) => {
      if (blob !== null) {
        demoImages.set(file.path, blob);
      }
    });
  }
}

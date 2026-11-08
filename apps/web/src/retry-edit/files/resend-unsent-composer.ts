import type { ChoiceSave } from "../../attachments/images-choice/images-as-files-choice.ts";
import type { StrictInsert } from "../../composer/composer-insert.ts";
import type { Unsent } from "../resend-unsent-store.ts";
import type { Restored } from "./resend-unsent-restore.ts";

type Deps = {
  restoreFiles(ids: readonly string[]): Promise<Restored>;
  keepChoice(): ChoiceSave;
  insertText(text: string): StrictInsert;
};

const KEPT = "This browser could not keep your message safe. Free some space and try again.";

/* text goes last: earlier steps repeat safely, text would double */
export async function putInComposer(
  deps: Deps,
  unsent: Pick<Unsent, "text" | "attachments" | "imagesAsFiles">,
): Promise<Restored> {
  const files = await deps.restoreFiles(unsent.attachments);

  if (files.kind === "failed") {
    return { kind: "failed", message: `Files not restored. ${files.message}` };
  }

  if (unsent.imagesAsFiles && deps.keepChoice().kind === "failed") {
    return { kind: "failed", message: KEPT };
  }

  if (deps.insertText(unsent.text ?? "").kind === "failed") {
    return { kind: "failed", message: KEPT };
  }

  return { kind: "restored" };
}

/* a run while another is going is dropped: null */
export function singleFlight<T>(): (task: () => Promise<T>) => Promise<T | null> {
  let running = false;

  return async (task) => {
    if (running) {
      return null;
    }

    running = true;

    try {
      return await task();
    } finally {
      running = false;
    }
  };
}

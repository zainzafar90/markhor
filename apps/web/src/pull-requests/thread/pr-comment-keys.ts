export type PrBoxKey = {
  key: string;
  shift: boolean;
  ctrl: boolean;
  meta: boolean;
  alt: boolean;
  /* isComposing or keyCode 229 */
  composing: boolean;
};

export type PrBoxAction = "post" | "cancel";

/* null: the textarea handles it */
export function prBoxKeyAction(input: PrBoxKey): PrBoxAction | null {
  if (input.composing) {
    return null;
  }

  if (input.key === "Escape") {
    return "cancel";
  }

  if (input.key !== "Enter" || input.shift || input.alt) {
    return null;
  }

  return input.ctrl || input.meta ? "post" : null;
}

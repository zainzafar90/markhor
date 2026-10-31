export type CommentKey = {
  key: string;
  shift: boolean;
  ctrl: boolean;
  meta: boolean;
  alt: boolean;
  /* isComposing or keyCode 229 */
  composing: boolean;
};

export type CommentKeyAction = "save" | "save-send" | "cancel";

/* null: let the textarea handle it */
export function commentKeyAction(input: CommentKey): CommentKeyAction | null {
  if (input.composing) {
    return null;
  }

  if (input.key === "Escape") {
    return "cancel";
  }

  if (input.key !== "Enter" || input.shift || input.alt) {
    return null;
  }

  return input.ctrl || input.meta ? "save-send" : "save";
}

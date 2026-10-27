type FindKey = Pick<KeyboardEvent, "key" | "metaKey" | "ctrlKey" | "altKey" | "shiftKey">;

export function hasCommand(event: Pick<FindKey, "metaKey" | "ctrlKey">, mac: boolean): boolean {
  return mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey;
}

/* Safari ends IME composition with keyCode 229 */
const IME_KEY_CODE = 229;

export function isComposingKey(event: { isComposing: boolean; keyCode: number }): boolean {
  return event.isComposing || event.keyCode === IME_KEY_CODE;
}

/* anywhere in the bar; a handled Escape stays handled */
export function closesFind(event: {
  key: string;
  isComposing: boolean;
  keyCode: number;
  defaultPrevented: boolean;
}): boolean {
  return event.key === "Escape" && !event.defaultPrevented && !isComposingKey(event);
}

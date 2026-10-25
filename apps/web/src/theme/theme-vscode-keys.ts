import type { ThemeRole } from "./theme-roles.ts";

/* first key present wins; README "Roles" table */
export const VSCODE_KEYS: Partial<Record<ThemeRole, readonly string[]>> = {
  bg: ["editor.background"],
  "bg-sidebar": ["sideBar.background", "activityBar.background", "panel.background"],
  "bg-rail": ["activityBar.background", "sideBar.background"],
  "bg-raised": ["editorWidget.background", "quickInput.background", "dropdown.background"],
  "bg-subtle": ["editorGroupHeader.tabsBackground", "tab.inactiveBackground"],
  "bg-hover": ["list.hoverBackground", "toolbar.hoverBackground"],
  "bg-active": ["list.activeSelectionBackground", "list.inactiveSelectionBackground"],
  "bg-user": ["input.background"],
  border: ["panel.border", "widget.border", "contrastBorder"],
  "border-strong": ["input.border", "widget.border", "focusBorder"],
  text: ["foreground", "editor.foreground"],
  "text-muted": ["descriptionForeground", "tab.inactiveForeground"],
  "text-faint": ["disabledForeground", "input.placeholderForeground"],
  accent: ["button.background"],
  "accent-text": ["button.foreground"],
  "accent-tint": ["textLink.foreground", "focusBorder"],
  focus: ["focusBorder"],
  selection: ["editor.selectionBackground"],
  "scrollbar-thumb": ["scrollbarSlider.background"],
  backdrop: ["widget.shadow"],
  shadow: ["widget.shadow"],
  "tone-blue": ["charts.blue", "editorInfo.foreground"],
  "tone-amber": ["charts.yellow", "editorWarning.foreground"],
  "tone-orange": ["charts.orange"],
  "tone-red": ["charts.red", "editorError.foreground", "errorForeground"],
  "tone-green": ["charts.green", "gitDecoration.addedResourceForeground"],
  "tone-gray": ["disabledForeground"],
  "tone-blue-bg": ["editorInfo.background"],
  "tone-amber-bg": ["editorWarning.background"],
  "tone-red-bg": ["inputValidation.errorBackground", "editorError.background"],
  "code-bg": ["textCodeBlock.background"],
  "code-inline-bg": ["textPreformat.background"],
  "syntax-addition-bg": ["diffEditor.insertedLineBackground", "diffEditor.insertedTextBackground"],
  "syntax-deletion-bg": ["diffEditor.removedLineBackground", "diffEditor.removedTextBackground"],
};

/* these keep their alpha; every other role is flattened */
export const ALPHA_ROLES: ReadonlySet<ThemeRole> = new Set([
  "selection",
  "scrollbar-thumb",
  "backdrop",
  "shadow",
]);

type SyntaxRole =
  | "syntax-keyword"
  | "syntax-string"
  | "syntax-number"
  | "syntax-comment"
  | "syntax-title"
  | "syntax-type"
  | "syntax-attr";

/* ordered: the first needle a scope contains wins */
const SCOPE_ROLES: readonly (readonly [string, SyntaxRole | null])[] = [
  ["comment", "syntax-comment"],
  ["keyword.operator", null],
  ["keyword", "syntax-keyword"],
  ["storage", "syntax-keyword"],
  ["string", "syntax-string"],
  ["constant.numeric", "syntax-number"],
  ["constant.language", "syntax-number"],
  ["entity.name.type", "syntax-type"],
  ["support.type", "syntax-type"],
  ["entity.name.function", "syntax-title"],
  ["support.function", "syntax-title"],
  ["entity.other.attribute", "syntax-attr"],
  ["variable.parameter", "syntax-attr"],
];

const SEMANTIC_ROLES: Readonly<Record<string, SyntaxRole>> = {
  comment: "syntax-comment",
  keyword: "syntax-keyword",
  modifier: "syntax-keyword",
  string: "syntax-string",
  regexp: "syntax-string",
  number: "syntax-number",
  type: "syntax-type",
  class: "syntax-type",
  interface: "syntax-type",
  enum: "syntax-type",
  struct: "syntax-type",
  function: "syntax-title",
  method: "syntax-title",
  parameter: "syntax-attr",
  decorator: "syntax-attr",
};

export function scopeRole(scope: string): SyntaxRole | null {
  const lower = scope.toLowerCase();

  return SCOPE_ROLES.find(([needle]) => lower.includes(needle))?.[1] ?? null;
}

export function semanticRole(selector: string): SyntaxRole | null {
  const token = selector.split(/[.:]/)[0]?.toLowerCase() ?? "";

  return Object.hasOwn(SEMANTIC_ROLES, token) ? (SEMANTIC_ROLES[token] ?? null) : null;
}

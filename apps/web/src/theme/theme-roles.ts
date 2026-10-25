/* every colour the UI paints comes from one of these */
export const THEME_ROLES = [
  "bg",
  "bg-sidebar",
  "bg-rail",
  "bg-raised",
  "bg-subtle",
  "bg-hover",
  "bg-active",
  "bg-user",
  "border",
  "border-strong",
  "text",
  "text-muted",
  "text-faint",
  "accent",
  "accent-text",
  "accent-tint",
  "focus",
  "selection",
  "scrollbar-thumb",
  "backdrop",
  "shadow",
  "tone-blue",
  "tone-amber",
  "tone-orange",
  "tone-red",
  "tone-green",
  "tone-gray",
  "tone-blue-bg",
  "tone-amber-bg",
  "tone-red-bg",
  "tone-green-bg",
  "code-bg",
  "code-inline-bg",
  "syntax-keyword",
  "syntax-string",
  "syntax-number",
  "syntax-comment",
  "syntax-title",
  "syntax-type",
  "syntax-attr",
  "syntax-addition-bg",
  "syntax-deletion-bg",
] as const;

export type ThemeRole = (typeof THEME_ROLES)[number];

export type ThemeColors = Readonly<Record<ThemeRole, string>>;

export type ThemeScheme = "light" | "dark";

export type Theme = {
  readonly name: string;
  readonly label: string;
  readonly scheme: ThemeScheme;
  readonly colors: ThemeColors;
};

export function isThemeRole(value: string): value is ThemeRole {
  return THEME_ROLES.some((role) => role === value);
}

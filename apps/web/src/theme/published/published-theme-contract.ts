import { fail, isRecord, readExact, readUuid } from "../../contract/contract-reader.ts";
import { readCustomTheme } from "../theme-custom.ts";
import type { Theme } from "../theme-roles.ts";

/* slugs never hold a double dash */
export const PUBLISHED_THEME_NAME = "custom-shared--server";

export type PublishedTheme = { environment_id: string; theme: Theme | null };

export type PublishedThemeBody = Pick<Theme, "label" | "scheme" | "colors">;

export type SetPublishedTheme = { theme: PublishedThemeBody | null };

export function publishedBody(theme: Theme): PublishedThemeBody {
  const { label, scheme, colors } = theme;

  return { label, scheme, colors };
}

/* server theme is untrusted input */
export function readPublishedTheme(value: unknown): PublishedTheme {
  const reply = readExact(value, "published_theme", ["environment_id", "theme"]);
  const raw = reply.raw("theme");

  if (raw === null) {
    return { environment_id: readUuid(reply, "environment_id"), theme: null };
  }

  if (!isRecord(raw)) {
    return fail("published_theme.theme", "expected object or null");
  }

  const theme = readCustomTheme({ ...raw, name: PUBLISHED_THEME_NAME });

  return theme
    ? { environment_id: readUuid(reply, "environment_id"), theme }
    : fail("published_theme.theme", "not a valid theme");
}

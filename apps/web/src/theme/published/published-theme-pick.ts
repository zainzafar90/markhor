import { PUBLISHED_THEME_NAME } from "./published-theme-contract.ts";
import type { Theme } from "../theme-roles.ts";

/* a local custom theme, not the shared copy */
export function shareableTheme(chosenName: string | null, custom: readonly Theme[]): Theme | null {
  return (
    custom.find((theme) => theme.name === chosenName && theme.name !== PUBLISHED_THEME_NAME) ?? null
  );
}

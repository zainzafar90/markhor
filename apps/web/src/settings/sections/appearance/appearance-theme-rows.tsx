import type { ReactElement } from "react";

import { usePublishedTheme } from "../../../theme/published/use-published-theme.ts";
import { useNamedThemes } from "../../../theme/use-named-themes.ts";
import { useThemeState } from "../../../theme/use-theme-choice.ts";
import { SettingsProblem, SettingsRow } from "../../page/settings-row.tsx";
import { ThemeOrbs } from "./appearance-theme-orbs.tsx";
import { ThemeActions } from "./appearance-theme-actions.tsx";

export type ThemeDialog = "more" | "import" | "online" | "design" | null;

export function ThemeRows(props: { onDialog(dialog: ThemeDialog): void }): ReactElement {
  const state = useThemeState();
  const named = useNamedThemes();
  const sharing = usePublishedTheme();
  const { choice } = state;
  const everything = [...named, ...state.custom, ...(state.published ? [state.published] : [])];
  const chosen =
    choice.kind === "named" ? everything.find((theme) => theme.name === choice.name) : null;
  const total = named.length + state.custom.length;

  return (
    <>
      <SettingsRow
        title="Colour theme"
        note={
          chosen ? `${chosen.label}. ${total} to pick from.` : `${total} to pick from, with search.`
        }
      >
        <ThemeOrbs
          themes={named}
          chosen={chosen}
          total={total}
          onAll={() => props.onDialog("more")}
        />
      </SettingsRow>
      <SettingsRow
        title="Your themes"
        note={
          state.published
            ? `${state.published.label} is offered on every device paired to this server.`
            : "Import, find online, design your own, or share one."
        }
      >
        <ThemeActions published={state.published} sharing={sharing} onDialog={props.onDialog} />
      </SettingsRow>
      {sharing.problem && <SettingsProblem>{sharing.problem}</SettingsProblem>}
      {state.unsaved && (
        <SettingsProblem>
          This device would not save the theme; it lasts until reload.
        </SettingsProblem>
      )}
    </>
  );
}

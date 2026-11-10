import { lazy, Suspense, useState, type ReactElement } from "react";

import { Segmented, type SegmentOption } from "../../ui/segmented.tsx";
import { parseThemeChoice, serializeThemeChoice } from "../../theme/theme-choice.ts";
import {
  parseRoundness,
  setRoundness,
  useRoundnessState,
  type Roundness,
} from "../../theme/roundness-store.ts";
import { usePublishedTheme } from "../../theme/published/use-published-theme.ts";
import { revealTheme } from "../../theme/theme-reveal.ts";
import { themeStore } from "../../theme/theme-store.ts";
import { useNamedThemes } from "../../theme/use-named-themes.ts";
import { useThemeState } from "../../theme/use-theme-choice.ts";
import { SettingsGroup, SettingsProblem, SettingsRow } from "../page/settings-row.tsx";
import { ContrastRow, PanelMotionRow } from "./feel/feel-appearance-rows.tsx";
import { TerminalFontRow } from "./terminal-font-row.tsx";
import { TypographyRows } from "./typography/typography-rows.tsx";

const ThemeMoreDialog = lazy(() =>
  import("../../theme/theme-more-dialog.tsx").then((module) => ({
    default: module.ThemeMoreDialog,
  })),
);
const ThemeImportDialog = lazy(() =>
  import("../../theme/theme-import-dialog.tsx").then((module) => ({
    default: module.ThemeImportDialog,
  })),
);

const OpenVsxDialog = lazy(() =>
  import("../../theme/openvsx/openvsx-dialog.tsx").then((module) => ({
    default: module.OpenVsxDialog,
  })),
);

const BASE_OPTIONS: readonly SegmentOption<string>[] = [
  { value: "system", label: "System" },
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
];

const ROUNDNESS: readonly SegmentOption<Roundness>[] = [
  { value: "sharp", label: "Sharp" },
  { value: "soft", label: "Soft" },
  { value: "round", label: "Round" },
];

const ThemeEditorDialog = lazy(() =>
  import("../../theme/editor/theme-editor-dialog.tsx").then((module) => ({
    default: module.ThemeEditorDialog,
  })),
);

type Dialog = "more" | "import" | "online" | "design" | null;

function ThemeRows(props: { onDialog(dialog: Dialog): void }): ReactElement {
  const state = useThemeState();
  const named = useNamedThemes();
  const sharing = usePublishedTheme();
  const value = serializeThemeChoice(state.choice);
  const { choice } = state;
  const chosen =
    choice.kind === "named"
      ? [...named, ...state.custom, ...(state.published ? [state.published] : [])].find(
          (theme) => theme.name === choice.name,
        )
      : null;

  return (
    <>
      <SettingsRow title="Appearance" note="System follows your device's light or dark setting.">
        <Segmented
          label="Theme"
          options={BASE_OPTIONS}
          value={chosen?.scheme ?? value}
          onChange={(next) => revealTheme(() => themeStore.choose(parseThemeChoice(next)))}
        />
      </SettingsRow>
      <SettingsRow
        title="Colour theme"
        note={
          chosen
            ? `${chosen.label}. ${named.length + state.custom.length} to pick from.`
            : `${named.length + state.custom.length} to pick from, with search.`
        }
      >
        <button type="button" className="button small" onClick={() => props.onDialog("more")}>
          Choose…
        </button>
      </SettingsRow>
      <SettingsRow title="Import a theme" note="Bring a VS Code colour theme from a file or paste.">
        <button type="button" className="button small" onClick={() => props.onDialog("import")}>
          Import…
        </button>
      </SettingsRow>
      <SettingsRow
        title="Find a theme online"
        note="Search Open VSX for a colour theme. Only the theme is downloaded."
      >
        <button type="button" className="button small" onClick={() => props.onDialog("online")}>
          Search…
        </button>
      </SettingsRow>
      <SettingsRow
        title="Design a theme"
        note="Start from any theme, change its colours, then save, export or import it."
      >
        <button type="button" className="button small" onClick={() => props.onDialog("design")}>
          Design…
        </button>
      </SettingsRow>
      <SettingsRow
        title="Share a theme"
        note={
          state.published
            ? `${state.published.label} is offered on every device paired to this server.`
            : "Offer one of your custom themes on every device paired to this server."
        }
      >
        <button
          type="button"
          className="button small"
          disabled={sharing.saving || sharing.local === null}
          title={sharing.local === null ? "Choose a custom theme first" : undefined}
          onClick={() => sharing.local && sharing.share(sharing.local)}
        >
          Share this theme
        </button>
        {state.published && (
          <button
            type="button"
            className="button small"
            disabled={sharing.saving}
            onClick={sharing.stop}
          >
            Stop sharing
          </button>
        )}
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

function RoundnessRow(): ReactElement {
  const { value, unsaved } = useRoundnessState();

  return (
    <>
      <SettingsRow title="Roundness" note="Corners on buttons, cards and panels.">
        <Segmented
          label="Roundness"
          options={ROUNDNESS}
          value={value}
          onChange={(next) => setRoundness(parseRoundness(next))}
        />
      </SettingsRow>
      {unsaved && (
        <SettingsProblem>
          This device would not save the roundness; it lasts until reload.
        </SettingsProblem>
      )}
    </>
  );
}

export function AppearanceSection(): ReactElement {
  const [dialog, setDialog] = useState<Dialog>(null);

  return (
    <>
      <SettingsGroup>
        <ThemeRows onDialog={setDialog} />
        <RoundnessRow />
        <ContrastRow />
        <PanelMotionRow />
        <TerminalFontRow />
        <TypographyRows />
      </SettingsGroup>
      <Suspense fallback={null}>
        {dialog === "more" && <ThemeMoreDialog onClose={() => setDialog(null)} />}
        {dialog === "design" && <ThemeEditorDialog onClose={() => setDialog(null)} />}
        {dialog === "online" && <OpenVsxDialog onClose={() => setDialog(null)} />}
        {dialog === "import" && <ThemeImportDialog onClose={() => setDialog(null)} />}
      </Suspense>
    </>
  );
}

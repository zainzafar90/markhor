import { lazy, Suspense, useState, type ReactElement } from "react";

import { Segmented, type SegmentOption } from "../../ui/segmented.tsx";
import {
  parseRoundness,
  setRoundness,
  useRoundnessState,
  type Roundness,
} from "../../theme/roundness-store.ts";
import {
  SettingsAnchor,
  SettingsGroup,
  SettingsProblem,
  SettingsRow,
} from "../page/settings-row.tsx";
import { ThemeRows, type ThemeDialog } from "./appearance/appearance-theme-rows.tsx";
import { ModePicker } from "./appearance/appearance-mode-picker.tsx";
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
  const [dialog, setDialog] = useState<ThemeDialog>(null);

  return (
    <>
      <SettingsAnchor title="Appearance">
        <ModePicker />
      </SettingsAnchor>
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

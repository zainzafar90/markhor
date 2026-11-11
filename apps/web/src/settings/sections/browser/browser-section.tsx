import type { ReactElement } from "react";

import { WIDTHS, type PreviewWidth } from "../../../preview/preview-more-items.ts";
import {
  PREVIEW_WIDTHS,
  savePreviewWidth,
  usePreviewWidth,
} from "../../../preview/width/preview-width-store.ts";
import {
  PREVIEW_ZOOMS,
  savePreviewZoom,
  usePreviewZoom,
} from "../../../preview/zoom/preview-zoom-store.ts";
import { deviceStorage } from "../../device-storage.ts";
import { BrowserFlagRows } from "./browser-flag-rows.tsx";
import { BrowserHomeRow } from "./browser-home-row.tsx";
import { BrowserSearchRow } from "./browser-search-row.tsx";
import { SettingsGroup, SettingsRow } from "../../page/settings-row.tsx";
import { SettingsSelect, type SelectChoice } from "../../page/settings-select.tsx";

const LABELS: Record<PreviewWidth, string> = {
  full: "Full width",
  tablet: `Tablet, ${WIDTHS.tablet} px`,
  phone: `Phone, ${WIDTHS.phone} px`,
};

const CHOICES: readonly SelectChoice<PreviewWidth>[] = PREVIEW_WIDTHS.map((value) => ({
  value,
  label: LABELS[value],
}));

const ZOOM_CHOICES: readonly SelectChoice<string>[] = PREVIEW_ZOOMS.map((value) => ({
  value: String(value),
  label: `${value}%`,
}));

export function BrowserSection(): ReactElement {
  const width = usePreviewWidth();
  const zoom = usePreviewZoom();

  return (
    <SettingsGroup title="Preview">
      <SettingsRow
        title="Default preview width"
        note="How wide the preview opens. The pane menu changes it for one open."
      >
        <SettingsSelect
          label="Default preview width"
          choices={CHOICES}
          value={width}
          onChange={(next) => {
            if (!savePreviewWidth(deviceStorage(), next)) {
              console.warn("markhor: preview width not saved");
            }
          }}
        />
      </SettingsRow>
      <SettingsRow title="Default preview zoom" note="How large pages look in the preview.">
        <SettingsSelect
          label="Default preview zoom"
          choices={ZOOM_CHOICES}
          value={String(zoom)}
          onChange={(next) => {
            const picked = PREVIEW_ZOOMS.find((value) => String(value) === next);

            if (picked !== undefined && !savePreviewZoom(deviceStorage(), picked)) {
              console.warn("markhor: preview zoom not saved");
            }
          }}
        />
      </SettingsRow>
      <BrowserHomeRow />
      <BrowserSearchRow />
      <BrowserFlagRows />
    </SettingsGroup>
  );
}

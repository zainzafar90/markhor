import type { ReactElement } from "react";

import {
  SEARCH_ENGINES,
  SEARCH_ENGINE_LABELS,
  parseSearchEngine,
} from "../../../preview/search/preview-search-engines.ts";
import { saveSearchEngine, useSearchEngine } from "../../../preview/search/preview-search-store.ts";
import { deviceStorage } from "../../device-storage.ts";
import { SettingsRow } from "../../page/settings-row.tsx";
import { SettingsSelect, type SelectChoice } from "../../page/settings-select.tsx";

const CHOICES: readonly SelectChoice<string>[] = SEARCH_ENGINES.map((value) => ({
  value,
  label: SEARCH_ENGINE_LABELS[value],
}));

export function BrowserSearchRow(): ReactElement {
  const engine = useSearchEngine();

  return (
    <SettingsRow
      title="Search engine"
      note="Used when you type words, not an address, in the preview bar. It opens in a new tab."
    >
      <SettingsSelect
        label="Search engine"
        choices={CHOICES}
        value={engine}
        onChange={(next) => {
          if (!saveSearchEngine(deviceStorage(), parseSearchEngine(next))) {
            console.warn("markhor: search engine not saved");
          }
        }}
      />
    </SettingsRow>
  );
}

import { useState, useSyncExternalStore, type ReactElement } from "react";

import { MAX_FONT, MIN_FONT, DEFAULT_FONT } from "../../../terminal/terminal-size.ts";
import {
  resetTerminalSize,
  saveTerminalSize,
  terminalSizeStore,
} from "../../../terminal/size/terminal-size-store.ts";
import { saveFontSize, typographyStore } from "../../../typography/typography-store.ts";
import { SIZE_SPECS, type SizeKind } from "../../../typography/typography-values.ts";
import { SettingsProblem, SettingsRow } from "../../page/settings-row.tsx";
import { FontSizeField } from "./font-size-field.tsx";

type SizeControl = {
  title: string;
  note: string;
  min: number;
  max: number;
  fallback: number;
  value: number;
  save(size: number | null): boolean;
};

function SizeRow(props: SizeControl): ReactElement {
  const [failed, setFailed] = useState(false);
  const { value, fallback } = props;

  return (
    <>
      <SettingsRow title={props.title} note={props.note}>
        <FontSizeField
          label={props.title}
          value={value}
          min={props.min}
          max={props.max}
          onCommit={(size) => setFailed(!props.save(size))}
        />
        <span className="settings-unit">px</span>
        <button
          type="button"
          className="button small"
          disabled={value === fallback}
          onClick={() => setFailed(!props.save(null))}
        >
          Reset
        </button>
      </SettingsRow>
      {failed && <SettingsProblem>This browser would not save the size.</SettingsProblem>}
    </>
  );
}

const TEXT_ROWS: readonly { kind: SizeKind; title: string; note: string }[] = [
  { kind: "ui", title: "Interface size", note: "Scales text across the app." },
  { kind: "prompt", title: "Prompt size", note: "Text in the message box." },
  { kind: "code", title: "Code size", note: "Code blocks in chat." },
];

export function TypographySizeRows(): ReactElement {
  const { sizes } = useSyncExternalStore(typographyStore.subscribe, typographyStore.get);
  const terminal = useSyncExternalStore(terminalSizeStore.subscribe, terminalSizeStore.get);

  return (
    <>
      {TEXT_ROWS.map(({ kind, title, note }) => {
        const spec = SIZE_SPECS[kind];

        return (
          <SizeRow
            key={kind}
            title={title}
            note={note}
            min={spec.min}
            max={spec.max}
            fallback={spec.fallback}
            value={sizes[kind] ?? spec.fallback}
            save={(size) => saveFontSize(kind, size)}
          />
        );
      })}
      <SizeRow
        title="Terminal size"
        note="Text in terminals. Pinching a terminal sets this too."
        min={MIN_FONT}
        max={MAX_FONT}
        fallback={DEFAULT_FONT}
        value={terminal}
        save={(size) => (size === null ? resetTerminalSize() : saveTerminalSize(size))}
      />
    </>
  );
}

import { useState, type ReactElement } from "react";

import { SettingsProblem, SettingsRow } from "../../page/settings-row.tsx";

/* per device: fonts are installed per machine */
export function FontFamilyRow(props: {
  title: string;
  note: string;
  placeholder: string;
  fallback: string;
  saved: string;
  save(input: string): boolean;
}): ReactElement {
  const { title, saved } = props;
  const [draft, setDraft] = useState<string | null>(null);
  const [failed, setFailed] = useState(false);

  function commit(): void {
    if (draft !== null) {
      setFailed(!props.save(draft));
    }

    setDraft(null);
  }

  return (
    <>
      <SettingsRow title={title} note={props.note}>
        {draft === null ? (
          <>
            <span className="settings-unit">{saved === "" ? props.fallback : saved}</span>
            <button type="button" className="button small" onClick={() => setDraft(saved)}>
              Edit
            </button>
          </>
        ) : (
          <input
            className="settings-input"
            aria-label={title}
            autoFocus
            autoComplete="off"
            autoCapitalize="none"
            spellCheck={false}
            placeholder={props.placeholder}
            value={draft}
            onChange={(event) => setDraft(event.target.value)}
            onBlur={commit}
            onKeyDown={(event) => {
              if (event.key === "Enter") {
                commit();
              } else if (event.key === "Escape") {
                setDraft(null);
              }
            }}
          />
        )}
      </SettingsRow>
      {failed && <SettingsProblem>This browser would not save the font.</SettingsProblem>}
    </>
  );
}

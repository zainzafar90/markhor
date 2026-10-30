import { useState, type ReactElement } from "react";

import { shellDictation, type ShellDictation } from "../../dictation/dictation-shell.ts";
import { SettingsProblem, SettingsRow } from "../page/settings-row.tsx";
import { SettingsSelect } from "../page/settings-select.tsx";

const SYSTEM = "";

let listing: Promise<string[]> | null = null;

/* one listing for every mount; a failure may retry */
function listLanguages(shell: ShellDictation): Promise<string[]> {
  listing ??= shell.languages().catch((error: unknown) => {
    listing = null;
    throw error;
  });

  return listing;
}

/* only languages this Mac can recognise on the device */
export function LanguageRow(props: {
  value: string | null;
  onChange(language: string | null): void;
}): ReactElement | null {
  const [languages, setLanguages] = useState<string[] | null>(null);
  const [failed, setFailed] = useState(false);
  const shell = shellDictation();

  if (shell === null) {
    return null;
  }

  /* listing makes recognizers, so wait for the first look */
  const load = (): void => {
    if (languages !== null) {
      return;
    }

    listLanguages(shell)
      .then((found) => {
        setFailed(false);
        setLanguages(found);
      })
      .catch((error: unknown) => {
        console.warn("markhor: cannot list dictation languages", error);
        setFailed(true);
      });
  };

  const shown = new Set([...(languages ?? []), ...(props.value ? [props.value] : [])]);
  const choices = [
    { value: SYSTEM, label: "System language" },
    ...[...shown].toSorted().map((tag) => ({ value: tag, label: tag })),
  ];

  return (
    <>
      <SettingsRow
        title="Dictation language"
        note="Only languages this Mac can recognise on the device."
      >
        <SettingsSelect
          label="Dictation language"
          choices={choices}
          value={props.value ?? SYSTEM}
          onWanted={load}
          onChange={(next) => props.onChange(next === SYSTEM ? null : next)}
        />
      </SettingsRow>
      {failed && (
        <SettingsProblem>Could not list the languages this Mac can recognise.</SettingsProblem>
      )}
    </>
  );
}

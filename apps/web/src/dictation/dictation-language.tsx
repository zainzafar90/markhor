import { useId, useState, type ReactElement } from "react";

import { shellDictation, type ShellDictation } from "./dictation-shell.ts";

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
export function DictationLanguage(props: {
  value: string | null;
  onChange(language: string | null): void;
}): ReactElement | null {
  const id = useId();
  const [languages, setLanguages] = useState<string[] | null>(null);
  const [failed, setFailed] = useState(false);
  const shell = shellDictation();

  if (shell === null) {
    return null;
  }

  /* listing makes recognizers, so wait for the first focus */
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

  return (
    <div className="dictation-language">
      <label htmlFor={id}>Dictation language</label>
      <select
        id={id}
        value={props.value ?? SYSTEM}
        onFocus={load}
        onMouseDown={load}
        onChange={(event) =>
          props.onChange(event.target.value === SYSTEM ? null : event.target.value)
        }
      >
        <option value={SYSTEM}>System language</option>
        {[...shown].toSorted().map((tag) => (
          <option key={tag} value={tag}>
            {tag}
          </option>
        ))}
      </select>
      {failed && (
        <p className="form-error" role="alert">
          Could not list the languages this Mac can recognise.
        </p>
      )}
    </div>
  );
}

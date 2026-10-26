import { useId, useState, type ReactElement } from "react";

import { shellDictation } from "./dictation-shell.ts";

const SYSTEM = "";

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
  function load(): void {
    if (languages !== null) {
      return;
    }

    shell
      ?.languages()
      .then((found) => {
        setFailed(false);
        setLanguages(found);
      })
      .catch((error: unknown) => {
        console.warn("zenro: cannot list dictation languages", error);
        setFailed(true);
      });
  }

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

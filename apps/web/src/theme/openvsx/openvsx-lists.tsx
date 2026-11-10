import type { ReactElement } from "react";

import { ThemeSwatch } from "../theme-list.tsx";
import type { FoundTheme } from "./openvsx-install.ts";
import type { OpenVsxExtension } from "./openvsx-search.ts";

const COUNT = new Intl.NumberFormat(undefined, { notation: "compact", maximumFractionDigits: 1 });

export function ExtensionList(props: {
  extensions: readonly OpenVsxExtension[];
  disabled: boolean;
  onGet(extension: OpenVsxExtension): void;
}): ReactElement {
  if (props.extensions.length === 0) {
    return <p className="form-hint">No themes found. Try another name.</p>;
  }

  return (
    <ul className="theme-list" aria-label="Themes on Open VSX">
      {props.extensions.map((each) => (
        <li key={each.id} className="theme-row">
          <button
            type="button"
            className="theme-option"
            disabled={props.disabled}
            onClick={() => props.onGet(each)}
          >
            <span className="theme-option-label">
              {each.name} <span className="form-hint">by {each.publisher}</span>
            </span>
            <span className="form-hint">{COUNT.format(each.downloads)} installs</span>
          </button>
        </li>
      ))}
    </ul>
  );
}

export function FoundList(props: {
  found: readonly FoundTheme[];
  picked: number | null;
  onPick(index: number): void;
}): ReactElement {
  return (
    <ul className="theme-list" aria-label="Themes in this extension">
      {props.found.map((each, index) => (
        <li key={`${each.label}-${index}`} className="theme-row">
          <button
            type="button"
            className="theme-option"
            aria-pressed={props.picked === index}
            disabled={each.result.kind === "invalid"}
            onClick={() => props.onPick(index)}
          >
            {each.result.kind === "ok" && <ThemeSwatch theme={each.result.theme} />}
            <span className="theme-option-label">{each.label}</span>
            {each.result.kind === "invalid" && (
              <span className="form-hint">{each.result.message}</span>
            )}
          </button>
        </li>
      ))}
    </ul>
  );
}

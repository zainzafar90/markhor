import { useEffect, useState, type ReactElement } from "react";

import { SettingsProblem, SettingsRow } from "../page/settings-row.tsx";
import { problemText } from "./desktop-prefs.ts";
import { cliShimPart, shimAction, shimNote, type ShimView } from "./cli-shim.ts";

type Verb = "state" | "install" | "remove";

export function CliShimRow(): ReactElement | null {
  const [view, setView] = useState<ShimView | null>(null);
  const [problem, setProblem] = useState<string | null>(null);

  function run(verb: Verb): void {
    cliShimPart()
      ?.[verb]()
      .then(
        (next) => {
          setView(next);
          setProblem(null);
        },
        (error: unknown) => setProblem(problemText(error)),
      );
  }

  /* read once when the screen opens */
  useEffect(() => {
    cliShimPart()
      ?.state()
      .then(setView, (error: unknown) => setProblem(problemText(error)));
  }, []);

  if (cliShimPart() === null) {
    return null;
  }

  const action = view === null ? null : shimAction(view);

  return (
    <>
      <SettingsRow
        title="Command line"
        note={view === null ? "Reading the command link…" : shimNote(view)}
      >
        {view !== null && action !== null && (
          <button type="button" className="button" onClick={() => run(action)}>
            {action === "install" ? "Install" : "Remove"}
          </button>
        )}
      </SettingsRow>
      {view?.path_hint != null && action === "remove" && (
        <SettingsRow
          title="Add to your PATH"
          note="That folder is not on PATH. Add this line to your shell profile."
        >
          <code>{view.path_hint}</code>
        </SettingsRow>
      )}
      {problem !== null && <SettingsProblem>{problem}</SettingsProblem>}
    </>
  );
}

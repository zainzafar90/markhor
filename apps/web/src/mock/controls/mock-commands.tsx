import type { ReactElement } from "react";

const COMMANDS: ReadonlyArray<{ codes: readonly string[]; does: string }> = [
  { codes: ["/fail", "/unknown", "/tool"], does: "Script the run" },
  { codes: ["/approve", "/approve-hang"], does: "Ask for approval" },
  { codes: ["/question", "/question-text", "/question-hang"], does: "Ask the user" },
  {
    codes: [
      "/recover-not-started",
      "/recover-completed",
      "/recover-interrupted",
      "/recover-unknown",
    ],
    does: "Crash, then recover",
  },
];

export function MockCommands(): ReactElement {
  return (
    <details className="mock-commands">
      <summary>Commands</summary>
      <ul>
        {COMMANDS.map((command) => (
          <li key={command.does}>
            <span>{command.does}</span>
            <span className="mock-codes">
              {command.codes.map((code) => (
                <code key={code}>{code}</code>
              ))}
            </span>
          </li>
        ))}
      </ul>
    </details>
  );
}

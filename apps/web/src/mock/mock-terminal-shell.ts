export const MOCK_PROMPT = "demo $ ";

export type MockShell = { line: string };

export type MockShellStep = { shell: MockShell; output: string; exited: boolean };

const FILES = ["README.md", "package.json", "src"];

export function newMockShell(): MockShell {
  return { line: "" };
}

function runCommand(line: string): { output: string; exited: boolean } {
  const [name = "", ...rest] = line.trim().split(/\s+/);

  switch (name) {
    case "":
      return { output: "", exited: false };
    case "help":
      return { output: "help echo ls pwd date clear exit\r\n", exited: false };
    case "echo":
      return { output: `${rest.join(" ")}\r\n`, exited: false };
    case "ls":
      return { output: `${FILES.join("  ")}\r\n`, exited: false };
    case "pwd":
      return { output: "/demo/project\r\n", exited: false };
    case "date":
      return { output: `${new Date().toString()}\r\n`, exited: false };
    case "clear":
      return { output: "\x1b[2J\x1b[H", exited: false };
    case "exit":
      return { output: "logout\r\n", exited: true };
    default:
      return { output: `${name}: command not found\r\n`, exited: false };
  }
}

/* a scripted shell good enough to see the pane work */
export function stepMockShell(shell: MockShell, text: string): MockShellStep {
  let line = shell.line;
  let output = "";

  for (let at = 0; at < text.length; at += 1) {
    const char = text.charAt(at);

    if (char === "\x1b") {
      /* skip the rest of an arrow key sequence */
      at += text.charAt(at + 1) === "[" ? 2 : 1;
    } else if (char === "\r") {
      const ran = runCommand(line);

      output += `\r\n${ran.output}`;
      line = "";

      if (ran.exited) {
        return { shell: { line }, output, exited: true };
      }

      output += MOCK_PROMPT;
    } else if (char === "\x7f") {
      if (line !== "") {
        line = line.slice(0, -1);
        output += "\b \b";
      }
    } else if (char === "\x03") {
      line = "";
      output += `^C\r\n${MOCK_PROMPT}`;
    } else if (char >= " ") {
      line += char;
      output += char;
    }
  }

  return { shell: { line }, output, exited: false };
}

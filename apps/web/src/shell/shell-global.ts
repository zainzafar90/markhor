const SHELL_NAMES = ["__markhorShell", "__zenroShell"] as const;

/* an older desktop app injects __zenroShell */
export function shellGlobal(): unknown {
  for (const name of SHELL_NAMES) {
    const shell: unknown = Reflect.get(window, name);

    if (shell !== undefined) {
      return shell;
    }
  }

  return undefined;
}

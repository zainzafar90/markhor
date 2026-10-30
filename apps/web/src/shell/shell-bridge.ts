function hasMethods<T>(value: unknown, methods: readonly string[]): value is T {
  return (
    typeof value === "object" &&
    value !== null &&
    methods.every((name) => typeof Reflect.get(value, name) === "function")
  );
}

export function inDesktopApp(): boolean {
  return Reflect.get(window, "__markhorShell") !== undefined;
}

/* null in browsers; only the desktop app injects it */
export function shellPart<T>(name: string, methods: readonly (keyof T & string)[]): T | null {
  const shell: unknown = Reflect.get(window, "__markhorShell");
  const part: unknown =
    typeof shell === "object" && shell !== null ? Reflect.get(shell, name) : undefined;

  return hasMethods<T>(part, methods) ? part : null;
}

import { shellGlobal } from "./shell-global.ts";

function hasMethods<T>(value: unknown, methods: readonly string[]): value is T {
  return (
    typeof value === "object" &&
    value !== null &&
    methods.every((name) => typeof Reflect.get(value, name) === "function")
  );
}

export function inDesktopApp(): boolean {
  return shellGlobal() !== undefined;
}

/* the Mac app draws its window controls over the page */
export function inMacApp(): boolean {
  const shell: unknown = shellGlobal();

  return typeof shell === "object" && shell !== null && Reflect.get(shell, "mac") === true;
}

/* null in browsers; only the desktop app injects it */
export function shellPart<T>(name: string, methods: readonly (keyof T & string)[]): T | null {
  const shell: unknown = shellGlobal();
  const part: unknown =
    typeof shell === "object" && shell !== null ? Reflect.get(shell, name) : undefined;

  return hasMethods<T>(part, methods) ? part : null;
}

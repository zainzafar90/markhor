export function shellGlobal(): unknown {
  return Reflect.get(window, "__markhorShell");
}

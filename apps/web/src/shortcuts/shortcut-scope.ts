import { actionById, type ActionId } from "./shortcut-actions.ts";

export function actionInScope(id: ActionId, target: unknown): boolean {
  const scope = actionById(id)?.scope;

  if (scope === "global") {
    return true;
  }

  if (typeof target !== "object" || target === null) {
    return false;
  }

  const closest: unknown = Reflect.get(target, "closest");
  const selector = scope === "editor" ? ".fe-surface, .fe-bar" : `.${scope}`;

  return typeof closest === "function" && Reflect.apply(closest, target, [selector]) !== null;
}

/* versioned records, unsent text and the shared token keep their zenro name */
const KEPT = /^zenro\.(?:[a-z][a-z-]*\.)*v\d|^zenro\.resend-unsent:|^zenro\.token$/;
const OLD_PREFIX = /^zenro(?=[.-])/;
const NEW_PREFIX = /^markhor(?=[.-])/;
/* peer storage prefixes keys with "<origin>|" */
const NAMESPACE = /^(?:(?!zenro[.-]|markhor[.-])[^|]*\|)?/;

function splitNamespace(key: string): [string, string] {
  const namespace = NAMESPACE.exec(key)?.[0] ?? "";

  return [namespace, key.slice(namespace.length)];
}

export function markhorKeyFor(key: string): string | null {
  const [namespace, name] = splitNamespace(key);

  if (!OLD_PREFIX.test(name) || KEPT.test(name)) {
    return null;
  }

  return namespace + name.replace(OLD_PREFIX, "markhor");
}

/* the old name a markhor key was migrated from, if it has one */
export function legacyKeyFor(key: string): string | null {
  const [namespace, name] = splitNamespace(key);

  if (!NEW_PREFIX.test(name)) {
    return null;
  }

  const legacy = namespace + name.replace(NEW_PREFIX, "zenro");

  return markhorKeyFor(legacy) === key ? legacy : null;
}

export function isDraftKey(key: string): boolean {
  return splitNamespace(key)[1].startsWith("markhor.draft:");
}

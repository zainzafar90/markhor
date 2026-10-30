import { legacyKeyFor } from "./legacy-key-names.ts";

type Readable = { getItem(key: string): string | null };

/* a new-name read finds an unmigrated old-name value */
export function installLegacyReadFallback(proto: Readable): void {
  const original = proto.getItem;

  proto.getItem = function (this: unknown, key: string): string | null {
    const value = original.call(this, key);
    const legacy = value === null ? legacyKeyFor(key) : null;

    return legacy === null ? value : original.call(this, legacy);
  };
}

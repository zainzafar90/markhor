import { deviceStorageLike } from "./device-storage.ts";
import { migrateLegacyKeys } from "./legacy-key-migration.ts";
import { installLegacyReadFallback } from "./legacy-read-fallback.ts";

const storage = deviceStorageLike();

if (storage !== null && migrateLegacyKeys(storage).failed > 0) {
  installLegacyReadFallback(Storage.prototype);
}

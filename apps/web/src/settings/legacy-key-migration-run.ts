import { deviceStorageLike } from "./device-storage.ts";
import { migrateLegacyKeys } from "./legacy-key-migration.ts";

const storage = deviceStorageLike();

if (storage !== null) {
  migrateLegacyKeys(storage);
}

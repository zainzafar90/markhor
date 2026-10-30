import { deviceStorageLike } from "./device-storage.ts";
import { repairRenamedKeys } from "./markhor-key-repair.ts";

const storage = deviceStorageLike();

if (storage !== null) {
  repairRenamedKeys(storage);
}

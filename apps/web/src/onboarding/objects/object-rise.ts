import { cameraOf } from "../iso/iso-projection.ts";
import type { Projection } from "../iso/iso-types.ts";

/* screen pixels for a height in floor units */
export function screenRise(height: number, projection: Projection): number {
  const { cosE, k } = cameraOf(projection);

  return height * cosE * k;
}

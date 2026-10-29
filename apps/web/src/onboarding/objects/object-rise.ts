import { cameraOf } from "../iso/iso-projection.ts";
import type { Projection } from "../iso/iso-types.ts";

export function screenRise(height: number, projection: Projection): number {
  const { cosE, k } = cameraOf(projection);

  return height * cosE * k;
}

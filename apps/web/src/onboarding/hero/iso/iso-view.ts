import { cameraOf } from "./iso-projection.ts";
import type { Projection, Vec3 } from "./iso-types.ts";

/* unit vector from the scene to the camera */
export function viewOf(projection: Projection): Vec3 {
  const { sinA, cosA, sinE, cosE } = cameraOf(projection);

  return [cosA * cosE, sinA * cosE, sinE];
}

/* screen-right on the floor */
export function rightOf(projection: Projection): Vec3 {
  const { sinA, cosA } = cameraOf(projection);

  return [sinA, -cosA, 0];
}

/* key light: upper left of the viewer */
export function lightOf(projection: Projection): Vec3 {
  const view = viewOf(projection);
  const right = rightOf(projection);
  const length = Math.hypot(
    0.5 * view[0] - 0.7 * right[0],
    0.5 * view[1] - 0.7 * right[1],
    0.5 * view[2] + 0.75,
  );

  return [
    (0.5 * view[0] - 0.7 * right[0]) / length,
    (0.5 * view[1] - 0.7 * right[1]) / length,
    (0.5 * view[2] + 0.75) / length,
  ];
}

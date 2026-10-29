import { boxCorners, insetPlan } from "../iso/iso-plan.ts";
import { haloOf, cylinder, slabOf } from "../iso/iso-solids.ts";
import { planOutline } from "../iso/iso-strokes.ts";
import { dotsSvg, lineSvg, solidSvg } from "../iso/iso-svg.ts";
import type { Plan } from "../iso/iso-types.ts";
import type { Roundness } from "../../theme/roundness-store.ts";
import { rig, type ObjectArt } from "./object-rig.ts";

const RADIUS: Record<Roundness, number> = { sharp: 1, soft: 6, round: 14 };

/* a card tile on a stand, its corners at the chosen roundness */
export function lookTile(roundness: Roundness, size: { w: number; h: number }): ObjectArt {
  const r = RADIUS[roundness];
  const base: Plan = { x: -42, y: -30, w: 84, d: 60, r: Math.max(2, r * 0.6) };
  const R = rig(boxCorners(base, -6, 9), size.w, size.h, 50, 8);
  const { P, at } = R;
  const tile: Plan = { x: -34, y: -22, w: 68, d: 44, r };
  const pill: Plan = { x: -26, y: -14, w: 28, d: 9, r: Math.min(r, 4.5) };
  const body = [
    `<path class="iso-halo" d="${haloOf(base, -6, 4, P)}"/>`,
    solidSvg(slabOf(base, -6, 4, P, 8, 0.8), { tone: "lo" }),
    solidSvg(slabOf(tile, -2, 6, P, 10, 1), { tone: "hi", crease: "lo", lit: true }),
    lineSvg(planOutline(insetPlan(tile, 4), 4, P, 10), "faint"),
    solidSvg(slabOf(pill, 4, 1.6, P, 6), { tone: "mid", crease: "none" }),
    solidSvg(cylinder({ cx: 18, cy: 10, radius: 3.2 }, 4, 1.6, P, 18), { tone: "mid" }),
    dotsSvg([at([18, 10, 5.6])], { size: 0.5, tone: "hi" }),
  ];

  return { label: `A card tile with ${roundness} corners`, body: body.join("") };
}

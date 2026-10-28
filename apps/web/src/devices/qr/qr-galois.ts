import { at } from "./qr-at.ts";

/* QR codes use GF(256) with this primitive polynomial */
const PRIMITIVE = 0x11d;

const EXP: number[] = [];
const LOG: number[] = Array.from({ length: 256 }, () => 0);

(function fillTables(): void {
  let value = 1;

  for (let power = 0; power < 255; power += 1) {
    EXP.push(value);
    LOG[value] = power;
    value <<= 1;

    if (value > 255) {
      value ^= PRIMITIVE;
    }
  }
})();

function multiply(left: number, right: number): number {
  if (left === 0 || right === 0) {
    return 0;
  }

  return at(EXP, (at(LOG, left) + at(LOG, right)) % 255);
}

/* highest power first, leading 1 included */
function generator(degree: number): number[] {
  let poly = [1];

  for (let power = 0; power < degree; power += 1) {
    const next = Array.from({ length: poly.length + 1 }, () => 0);

    poly.forEach((coefficient, index) => {
      next[index] = at(next, index) ^ coefficient;
      next[index + 1] = at(next, index + 1) ^ multiply(coefficient, at(EXP, power));
    });
    poly = next;
  }

  return poly;
}

/* the check bytes for one block of data bytes */
export function reedSolomon(data: readonly number[], checkLength: number): number[] {
  const poly = generator(checkLength);
  const remainder = Array.from({ length: checkLength }, () => 0);

  for (const byte of data) {
    const factor = byte ^ at(remainder, 0);

    remainder.shift();
    remainder.push(0);
    remainder.forEach((value, index) => {
      remainder[index] = value ^ multiply(at(poly, index + 1), factor);
    });
  }

  return remainder;
}

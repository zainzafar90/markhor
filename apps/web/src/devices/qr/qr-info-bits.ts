/* level M is 00 in the format field */
const LEVEL_M = 0;

function bchRemainder(value: number, polynomial: number, degree: number): number {
  let remainder = value << degree;
  const top = 1 << (bitLength(polynomial) - 1);

  for (let shift = bitLength(remainder) - bitLength(polynomial); shift >= 0; shift -= 1) {
    if ((remainder & (top << shift)) !== 0) {
      remainder ^= polynomial << shift;
    }
  }

  return remainder;
}

function bitLength(value: number): number {
  return value === 0 ? 0 : 32 - Math.clz32(value);
}

/* 15 bits, masked so it is never all zero */
export function formatBits(mask: number): number {
  const data = (LEVEL_M << 3) | mask;

  return ((data << 10) | bchRemainder(data, 0x537, 10)) ^ 0x5412;
}

/* 18 bits, versions 7 and up only */
export function versionBits(version: number): number {
  return (version << 12) | bchRemainder(version, 0x1f25, 12);
}

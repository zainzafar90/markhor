import { at } from "./qr-at.ts";
import { reedSolomon } from "./qr-galois.ts";
import { dataBytesOf, specFor } from "./qr-spec.ts";

const BYTE_MODE = 0b0100;
const PADS = [0xec, 0x11];

function pushBits(bits: number[], value: number, count: number): void {
  for (let shift = count - 1; shift >= 0; shift -= 1) {
    bits.push((value >> shift) & 1);
  }
}

function packBytes(bits: readonly number[]): number[] {
  const bytes: number[] = [];

  for (let start = 0; start < bits.length; start += 8) {
    bytes.push(bits.slice(start, start + 8).reduce((byte, bit) => (byte << 1) | bit, 0));
  }

  return bytes;
}

/* the message padded to the version's data capacity */
export function dataCodewords(bytes: Uint8Array, version: number): number[] {
  const capacity = dataBytesOf(specFor(version));
  const bits: number[] = [];

  pushBits(bits, BYTE_MODE, 4);
  pushBits(bits, bytes.length, version >= 10 ? 16 : 8);
  bytes.forEach((byte) => pushBits(bits, byte, 8));
  pushBits(bits, 0, Math.min(4, capacity * 8 - bits.length));

  while (bits.length % 8 !== 0) {
    bits.push(0);
  }

  const words = packBytes(bits);

  for (let pad = 0; words.length < capacity; pad += 1) {
    words.push(at(PADS, pad % 2));
  }

  return words;
}

function splitBlocks(words: readonly number[], version: number): number[][] {
  const blocks: number[][] = [];
  let start = 0;

  for (const [count, size] of specFor(version).groups) {
    for (let block = 0; block < count; block += 1) {
      blocks.push(words.slice(start, start + size));
      start += size;
    }
  }

  return blocks;
}

function interleaved(blocks: readonly (readonly number[])[]): number[] {
  const longest = Math.max(...blocks.map((block) => block.length));
  const out: number[] = [];

  for (let column = 0; column < longest; column += 1) {
    blocks.forEach((block) => {
      if (column < block.length) {
        out.push(at(block, column));
      }
    });
  }

  return out;
}

/* data bytes column by column, then check bytes the same way */
export function interleave(words: readonly number[], version: number): number[] {
  const blocks = splitBlocks(words, version);
  const checks = blocks.map((block) => reedSolomon(block, specFor(version).checkPerBlock));

  return [...interleaved(blocks), ...interleaved(checks)];
}

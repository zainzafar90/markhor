import { writeFileSync } from "node:fs";
import { deflateSync } from "node:zlib";

const TABLE = Int32Array.from({ length: 256 }, (_, n) => {
  let c = n;

  for (let k = 0; k < 8; k++) {
    c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  }

  return c;
});

function crc(buffer) {
  let c = -1;

  for (const byte of buffer) {
    c = TABLE[(c ^ byte) & 255] ^ (c >>> 8);
  }

  return (c ^ -1) >>> 0;
}

function chunk(type, data) {
  const head = Buffer.alloc(4);
  const tail = Buffer.alloc(4);
  const body = Buffer.concat([Buffer.from(type), data]);

  head.writeUInt32BE(data.length);
  tail.writeUInt32BE(crc(body));

  return Buffer.concat([head, body, tail]);
}

/* rgba: Uint8Array, row by row */
export function writePng(path, width, height, rgba) {
  const header = Buffer.alloc(13);
  const rows = Buffer.alloc((width * 4 + 1) * height);

  header.writeUInt32BE(width, 0);
  header.writeUInt32BE(height, 4);
  header[8] = 8;
  header[9] = 6;

  for (let y = 0; y < height; y++) {
    const start = y * (width * 4 + 1);

    Buffer.from(rgba.buffer, rgba.byteOffset + y * width * 4, width * 4).copy(rows, start + 1);
  }

  writeFileSync(
    path,
    Buffer.concat([
      Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
      chunk("IHDR", header),
      chunk("IDAT", deflateSync(rows, { level: 6 })),
      chunk("IEND", Buffer.alloc(0)),
    ]),
  );
}

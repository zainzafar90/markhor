import { readExact } from "./contract-reader.ts";

export type Usage = {
  input_tokens: number;
  output_tokens: number;
  cache_read_tokens: number | null;
  cache_write_tokens: number | null;
};

export function readUsage(value: unknown, path: string): Usage {
  const usage = readExact(value, path, [
    "input_tokens",
    "output_tokens",
    "cache_read_tokens",
    "cache_write_tokens",
  ]);

  return {
    input_tokens: usage.uint("input_tokens"),
    output_tokens: usage.uint("output_tokens"),
    cache_read_tokens: usage.nullableUint("cache_read_tokens"),
    cache_write_tokens: usage.nullableUint("cache_write_tokens"),
  };
}

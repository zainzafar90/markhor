import { readFile } from "node:fs/promises";

import { asObject, isObject, readString, SpecError } from "./spec-read.ts";
import type { TokenUsage } from "./usage-shape.ts";

export type ModelPrice = Record<keyof TokenUsage, number | null>;

export type PriceTable = { date: string; models: Record<string, ModelPrice> };

const FIELDS: readonly (keyof TokenUsage)[] = [
  "uncachedInput",
  "cacheRead",
  "cacheWrite5m",
  "cacheWrite1h",
  "output",
];

function readRate(entry: Record<string, unknown>, key: string, where: string): number | null {
  const amount = entry[key];

  if (amount === null) {
    return null;
  }

  if (typeof amount !== "number" || amount < 0) {
    throw new SpecError(`${where}.${key}: expected a price or null`);
  }

  return amount;
}

function readPrice(value: unknown, where: string): ModelPrice {
  const entry = asObject(value, where);

  return {
    uncachedInput: readRate(entry, "input", where),
    cacheRead: readRate(entry, "cacheRead", where),
    cacheWrite5m: readRate(entry, "cacheWrite5m", where),
    cacheWrite1h: readRate(entry, "cacheWrite1h", where),
    output: readRate(entry, "output", where),
  };
}

export function parsePrices(value: unknown, where: string): PriceTable {
  const table = asObject(value, where);
  const models = table["models"];

  if (!isObject(models)) {
    throw new SpecError(`${where}.models: expected an object`);
  }

  return {
    date: readString(table, "date", where),
    models: Object.fromEntries(
      Object.entries(models).map(([model, price]) => [
        model,
        readPrice(price, `${where}.${model}`),
      ]),
    ),
  };
}

export async function loadPrices(path: string): Promise<PriceTable> {
  return parsePrices(JSON.parse(await readFile(path, "utf8")), path);
}

/* "claude-opus-5-5[1m]" prices as "claude-opus-5-5" */
export function priceFor(table: PriceTable, model: string): ModelPrice | null {
  return table.models[model.replace(/\[.*\]$/, "")] ?? null;
}

export type Cost = { usd: number | null; lowerBoundUsd: number };

/* unknown tokens or prices make usd unknown */
export function costOf(usage: TokenUsage, price: ModelPrice | null): Cost {
  let usd: number | null = 0;
  let lowerBoundUsd = 0;

  for (const field of FIELDS) {
    const tokens = usage[field];
    const rate = price === null ? null : price[field];

    if (tokens === null || rate === null) {
      usd = tokens === 0 ? usd : null;
      continue;
    }

    lowerBoundUsd += (tokens * rate) / 1_000_000;
    usd = usd === null ? null : usd + (tokens * rate) / 1_000_000;
  }

  return { usd, lowerBoundUsd };
}

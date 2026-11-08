import type {
  ShareFormat,
  ShareInclude,
  ShareRequest,
} from "../contract/transfer/share-contract.ts";

type ShareRange = { from: number | null; to: number | null };

export type ShareOptions = {
  format: ShareFormat;
  range: ShareRange;
  include: ShareInclude;
};

export const DEFAULT_INCLUDE: ShareInclude = {
  tools: true,
  tool_output: false,
  thinking: false,
  images: false,
  bookmarks: false,
};

export function defaultOptions(fromOrdinal: number | null): ShareOptions {
  return {
    format: "markdown",
    range: { from: fromOrdinal, to: null },
    include: DEFAULT_INCLUDE,
  };
}

/* tool output cannot outlive tool steps */
export function setInclude(
  options: ShareOptions,
  key: keyof ShareInclude,
  value: boolean,
): ShareOptions {
  const include = { ...options.include, [key]: value };

  if (!include.tools) {
    include.tool_output = false;
  }

  return { ...options, include };
}

export function rangeProblem(range: ShareRange): string | null {
  const { from, to } = range;

  return from !== null && to !== null && from > to
    ? "The end of the range comes before its start."
    : null;
}

/* minutes east of UTC */
export function utcOffsetMinutes(
  now: Date = new Date(),
  zoneBehindMinutes: (at: Date) => number = (at) => at.getTimezoneOffset(),
): number {
  return -zoneBehindMinutes(now);
}

/* review the whole file, never a cut */
export function reviewRequest(options: ShareOptions, offsetMinutes: number): ShareRequest {
  return buildRequest(options, offsetMinutes, false);
}

export function buildRequest(
  options: ShareOptions,
  offsetMinutes: number,
  preview: boolean,
): ShareRequest {
  const { from, to } = options.range;

  return {
    format: options.format,
    ...(from !== null && { from_ordinal: from }),
    ...(to !== null && { to_ordinal: to }),
    include: options.include,
    utc_offset_minutes: offsetMinutes,
    preview,
  };
}

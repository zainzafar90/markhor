import type { ShareFormat, ShareInclude, ShareRequest } from "../contract/share-contract.ts";

/* ordinals of user messages; null is the chat's own start or end */
export type ShareRange = { from: number | null; to: number | null };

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

/* "Share from here" starts the range at that turn */
export function defaultOptions(fromOrdinal: number | null): ShareOptions {
  return {
    format: "markdown",
    range: { from: fromOrdinal, to: null },
    include: DEFAULT_INCLUDE,
  };
}

/* output belongs to the steps: it follows them off and cannot come on alone */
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

/* minutes east of UTC, as the server writes times */
export function utcOffsetMinutes(
  now: Date = new Date(),
  zoneBehindMinutes: (at: Date) => number = (at) => at.getTimezoneOffset(),
): number {
  return -zoneBehindMinutes(now);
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

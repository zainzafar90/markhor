import { createEnumSetting } from "./feel-enum-setting.ts";

export const TIMESTAMP_FORMATS = ["relative", "12h", "24h"] as const;

export type TimestampFormat = (typeof TIMESTAMP_FORMATS)[number];

export const timestampSetting = createEnumSetting(
  "markhor.timestamp-format",
  TIMESTAMP_FORMATS,
  "relative",
);

/* the one clock formatter; relative follows the locale */
export function clockLabel(date: Date, format: TimestampFormat, locale?: string): string {
  const base: Intl.DateTimeFormatOptions = { hour: "2-digit", minute: "2-digit" };

  if (format === "12h") {
    return date.toLocaleTimeString(locale, { ...base, hour12: true });
  }

  if (format === "24h") {
    return date.toLocaleTimeString(locale, { ...base, hourCycle: "h23" });
  }

  return date.toLocaleTimeString(locale, base);
}

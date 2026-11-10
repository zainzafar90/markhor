import { decodeEntities, elements } from "./office-xml.ts";

const MAX_SLIDES = 200;

export function slideNumber(name: string): number | null {
  const match = /^ppt\/slides\/slide(\d+)\.xml$/.exec(name);

  return match === null ? null : Number(match[1]);
}

/* one string per paragraph, empty ones dropped */
export function slideLines(xml: string): string[] {
  return elements(xml, "a:p")
    .map((paragraph) =>
      [...paragraph.inner.matchAll(/<a:t(?:\s[^>]*)?>([^<]*)<\/a:t>/g)]
        .map((run) => decodeEntities(run[1] ?? ""))
        .join("")
        .trim(),
    )
    .filter((line) => line !== "");
}

export function capSlides<T>(slides: readonly T[]): { slides: T[]; more: boolean } {
  return { slides: slides.slice(0, MAX_SLIDES), more: slides.length > MAX_SLIDES };
}

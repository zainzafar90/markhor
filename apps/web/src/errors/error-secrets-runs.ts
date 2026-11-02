export const HIDDEN = "[hidden]";

const RUN = /[A-Za-z0-9_\-+/=.]{24,}/g;

const UUID = /[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/gi;

const MIN_RUN = 24;

/* paths and identifiers switch kind rarely; keys often */
const NOISY = 0.3;

type Kind = "upper" | "lower" | "digit" | null;

function kindOf(char: string): Kind {
  if (char >= "A" && char <= "Z") {
    return "upper";
  }

  if (char >= "a" && char <= "z") {
    return "lower";
  }

  return char >= "0" && char <= "9" ? "digit" : null;
}

function switchRate(part: string): number {
  let switches = 0;
  let counted = 0;
  let previous: Kind = null;

  for (const char of part) {
    const kind = kindOf(char);

    if (kind !== null) {
      counted += 1;
      switches += previous !== null && previous !== kind ? 1 : 0;
    }

    previous = kind;
  }

  return counted === 0 ? 0 : switches / counted;
}

/* ids are shown, so UUIDs never count */
function secretLike(part: string): boolean {
  const judged = part.includes("-") ? part.replace(UUID, "") : part;
  const mixed = /[A-Z]/.test(judged) && /[a-z]/.test(judged) && /\d/.test(judged);

  return judged.length >= MIN_RUN && mixed && switchRate(judged) >= NOISY;
}

function maskRun(run: string): string {
  if (secretLike(run)) {
    return HIDDEN;
  }

  return run
    .split("/")
    .map((segment) => (secretLike(segment) ? HIDDEN : segment))
    .join("/");
}

/* a regex here rescans every dot run */
function withoutTrailingDots(text: string): string {
  let end = text.length;

  while (end > 0 && text[end - 1] === ".") {
    end -= 1;
  }

  return text.slice(0, end);
}

/* long random-looking runs: mixed case, digits, noisy */
export function withoutSecretRuns(text: string): string {
  return text.replace(RUN, (match: string) => {
    const run = withoutTrailingDots(match);

    return `${maskRun(run)}${match.slice(run.length)}`;
  });
}

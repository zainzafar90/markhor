export const SECRET_KEY =
  /token|secret|passw(?:or)?d|pwd|api[_-]?key|apikey|access[_-]?key|private[_-]?key|credentials?|cookie|authorization/;

const TALLY_WORDS: ReadonlySet<string> = new Set([
  "count",
  "limit",
  "budget",
  "usage",
  "used",
  "remaining",
]);

/* closed vocabulary: other words may mark credentials */
const COUNT_WORDS: ReadonlySet<string> = new Set([
  ...TALLY_WORDS,
  "tokens",
  "token",
  "max",
  "min",
  "input",
  "output",
  "prompt",
  "completion",
  "total",
  "cached",
  "cache",
  "read",
  "creation",
  "reasoning",
  "context",
]);

/* "max_tokens" counts usage; "read_token" is a credential */
function isTokenCount(key: string): boolean {
  const words = key
    .replace(/([a-z\d])([A-Z])/g, "$1_$2")
    .toLowerCase()
    .split(/[^a-z\d]+/)
    .filter((word) => word !== "");
  const counted = words.includes("tokens") || words.some((word) => TALLY_WORDS.has(word));

  return counted && words.every((word) => COUNT_WORDS.has(word));
}

export function isCredential(key: string): boolean {
  return SECRET_KEY.test(key.toLowerCase()) && !isTokenCount(key);
}

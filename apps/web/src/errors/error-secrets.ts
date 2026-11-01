import { HIDDEN, withoutSecretRuns } from "./error-secrets-runs.ts";

const URL = /\b([a-z][a-z0-9+.-]*:\/\/)([^\s"'<>`]+)/gi;

const URL_TRAILER = /[).,;:!\]]+$/;

/* raw header: value runs to line end */
const RAW_HEADER =
  /(?<![\w"'-])((?:proxy-)?authorization|(?:set-)?cookie)(\s*[:=][ \t]*)[^\r\n]+/gi;

const BEARER = /\b(bearer\s+)[A-Za-z0-9._~+/=-]{6,}/gi;

const SECRET_KEY =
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

const QUOTED = /([\w.-]+)(["']?\s*[:=]\s*)(["'])((?:\\.|[^\\\r\n])*?)(\3|$)/gm;

const KEYED = /([\w.-]+)(["']?\s*[:=]\s*)(["']?)([^\s"',;&}]+)/g;

const PREFIXED = [
  /sk-(?:ant-)?[A-Za-z0-9_-]{16,}/g,
  /(?:sk|rk)_(?:live|test)_[A-Za-z0-9]{16,}/g,
  /gh[pousr]_[A-Za-z0-9]{20,}/g,
  /github_pat_[A-Za-z0-9_]{20,}/g,
  /glpat-[A-Za-z0-9_-]{20,}/g,
  /markhor_[A-Za-z0-9_]{20,}/g,
  /xox[abprs]-[A-Za-z0-9-]{10,}/g,
  /AIza[A-Za-z0-9_-]{30,}/g,
  /(?:AKIA|ASIA)[A-Z0-9]{16}/g,
  /(?:npm|hf)_[A-Za-z0-9]{30,}/g,
  /eyJ[A-Za-z0-9_-]{6,}\.[A-Za-z0-9_-]{6,}(?:\.[A-Za-z0-9_-]+)?/g,
];

/* userinfo, query and fragment can all carry credentials */
function maskUrl(scheme: string, address: string): string {
  const trailer = URL_TRAILER.exec(address)?.[0] ?? "";
  const body = address.slice(0, address.length - trailer.length);
  const pathAt = body.search(/[/?#]/);
  const authority = pathAt === -1 ? body : body.slice(0, pathAt);
  const path = pathAt === -1 ? "" : body.slice(pathAt);
  const userEnd = authority.lastIndexOf("@");
  const host = userEnd === -1 ? authority : `${HIDDEN}@${authority.slice(userEnd + 1)}`;
  const queryAt = path.search(/[?#]/);
  const kept = queryAt === -1 ? path : `${path.slice(0, queryAt + 1)}${HIDDEN}`;

  return `${scheme}${host}${kept}${trailer}`;
}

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

function isCredential(key: string): boolean {
  return SECRET_KEY.test(key.toLowerCase()) && !isTokenCount(key);
}

function maskQuoted(
  match: string,
  key: string,
  separator: string,
  quote: string,
  _value: string,
  end: string,
): string {
  return isCredential(key) ? `${key}${separator}${quote}${HIDDEN}${end}` : match;
}

function maskKeyed(
  match: string,
  key: string,
  separator: string,
  quote: string,
  value: string,
): string {
  if (!isCredential(key) || value === HIDDEN) {
    return match;
  }

  return `${key}${separator}${quote}${HIDDEN}`;
}

/* --flag value, space separated; --flag=value is KEYED's */
const FLAG =
  /(?<![\w-])(--[\w-]+)([ \t]+)("[^"\r\n]*"|'[^'\r\n]*'|"[^\r\n]*|'[^\r\n]*|[^\s"'-][^\s"']*)/g;

function maskFlag(match: string, flag: string, space: string): string {
  return isCredential(flag.slice(2)) ? `${flag}${space}${HIDDEN}` : match;
}

function maskPrefixed(text: string): string {
  return PREFIXED.reduce((masked, pattern) => masked.replace(pattern, HIDDEN), text);
}

/* a display aid, not a security boundary */
export function withoutSecrets(raw: string): string {
  const steps = [
    (text: string) => text.replace(URL, (_, scheme: string, rest: string) => maskUrl(scheme, rest)),
    (text: string) => text.replace(RAW_HEADER, `$1$2${HIDDEN}`),
    (text: string) => text.replace(BEARER, `$1${HIDDEN}`),
    (text: string) => text.replace(QUOTED, maskQuoted),
    (text: string) => text.replace(KEYED, maskKeyed),
    (text: string) => text.replace(FLAG, maskFlag),
    maskPrefixed,
    withoutSecretRuns,
  ];

  return steps.reduce((text, step) => step(text), raw);
}

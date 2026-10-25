import { HIDDEN, withoutSecretRuns } from "./error-secrets-runs.ts";

const URL = /\b([a-z][a-z0-9+.-]*:\/\/)([^\s"'<>`]+)/gi;

const URL_TRAILER = /[).,;:!\]]+$/;

const AUTHORIZATION = /\b(authorization["']?\s*[:=]\s*["']?)([^\r\n"']+)/gi;

const BEARER = /\b(bearer\s+)[A-Za-z0-9._~+/=-]{6,}/gi;

const SECRET_KEY =
  /token|secret|passw(?:or)?d|pwd|api[_-]?key|apikey|access[_-]?key|private[_-]?key|credentials?|cookie/;

const KEYED = /([\w.-]+)(["']?\s*[:=]\s*)(["']?)([^\s"',;&}]+)/g;

const COUNT = /^\d{1,12}$/;

const PREFIXED = [
  /sk-(?:ant-)?[A-Za-z0-9_-]{16,}/g,
  /(?:sk|rk)_(?:live|test)_[A-Za-z0-9]{16,}/g,
  /gh[pousr]_[A-Za-z0-9]{20,}/g,
  /github_pat_[A-Za-z0-9_]{20,}/g,
  /glpat-[A-Za-z0-9_-]{20,}/g,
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

function maskKeyed(
  match: string,
  key: string,
  separator: string,
  quote: string,
  value: string,
): string {
  if (!SECRET_KEY.test(key.toLowerCase()) || COUNT.test(value) || value === HIDDEN) {
    return match;
  }

  return `${key}${separator}${quote}${HIDDEN}`;
}

function maskPrefixed(text: string): string {
  return PREFIXED.reduce((masked, pattern) => masked.replace(pattern, HIDDEN), text);
}

/* a display aid, not a security boundary */
export function withoutSecrets(raw: string): string {
  const steps = [
    (text: string) => text.replace(URL, (_, scheme: string, rest: string) => maskUrl(scheme, rest)),
    (text: string) => text.replace(AUTHORIZATION, `$1${HIDDEN}`),
    (text: string) => text.replace(BEARER, `$1${HIDDEN}`),
    (text: string) => text.replace(KEYED, maskKeyed),
    maskPrefixed,
    withoutSecretRuns,
  ];

  return steps.reduce((text, step) => step(text), raw);
}

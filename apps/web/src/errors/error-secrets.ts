import { containerEnd } from "./error-secrets-containers.ts";
import { isCredential, SECRET_KEY } from "./error-secrets-keys.ts";
import { HIDDEN, withoutSecretRuns } from "./error-secrets-runs.ts";

/* bounded scheme keeps scanning linear */
const URL = /([a-z][a-z0-9+.-]{0,31}:\/\/)([^\s"'<>`]+)/gi;

const URL_TRAILER = /[).,;:!\]]+$/;

/* raw header: value runs to line end */
const RAW_HEADER =
  /(?<![\w"'-])((?:proxy-)?authorization|(?:set-)?cookie)(\s*[:=][ \t]*)[^\r\n]+/gi;

const BEARER = /\b(bearer\s+)[A-Za-z0-9._~+/=-]{6,}/gi;

/* lookbehind and lookahead: only secret-named keys match */
const KEY = String.raw`(?<![\w.-])(?=[\w.-]*(?:${SECRET_KEY.source}))([\w.-]+)`;

const QUOTED = new RegExp(
  String.raw`${KEY}(["']?\s*[:=]\s*)(["'])((?:\\.|[^\\\r\n])*?)(\3|$)`,
  "gim",
);

/* JSON nested in a JSON string */
const ESCAPED = new RegExp(
  String.raw`${KEY}(\\+["']\s*[:=]\s*)(\\+)(["'])([^\r\n]*?)((?<!\\)\3\4|$)`,
  "gim",
);

const KEYED = new RegExp(
  String.raw`${KEY}((?:\\*["'])?\s*[:=]\s*)((?:\\*["'])?)((?:[^\s"',;&}\\]|\\+(?![\\"']))+)`,
  "gi",
);

const LISTED = new RegExp(String.raw`${KEY}((?:\\*["'])?\s*[:=]\s*)(?=[\[{])`, "gi");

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
  /(?<![A-Za-z0-9_-])eyJ[A-Za-z0-9_-]{6,}\.[A-Za-z0-9_-]{6,}(?:\.[A-Za-z0-9_-]+)?/g,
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

/* nested JSON leaves backslashes after it */
function isHidden(value: string): boolean {
  return value.startsWith(HIDDEN) && /^\\*$/.test(value.slice(HIDDEN.length));
}

function maskEscaped(
  _match: string,
  key: string,
  separator: string,
  slashes: string,
  quote: string,
  content: string,
  end: string,
): string {
  const inner = isCredential(key) ? HIDDEN : content.replace(ESCAPED, maskEscaped);

  return `${key}${separator}${slashes}${quote}${inner}${end}`;
}

function maskKeyed(
  match: string,
  key: string,
  separator: string,
  quote: string,
  value: string,
): string {
  if (!isCredential(key) || isHidden(value)) {
    return match;
  }

  return `${key}${separator}${quote}${HIDDEN}`;
}

function maskListed(text: string): string {
  let masked = "";
  let copied = 0;

  LISTED.lastIndex = 0;

  for (let head = LISTED.exec(text); head !== null; head = LISTED.exec(text)) {
    if (!isCredential(head[1] ?? "")) {
      continue;
    }

    const valueAt = head.index + head[0].length;

    masked += `${text.slice(copied, valueAt)}${HIDDEN}`;
    copied = containerEnd(text, valueAt);
    LISTED.lastIndex = copied;
  }

  return masked + text.slice(copied);
}

/* --flag value, space separated; --flag=value is KEYED's */
const FLAG_HEAD = /(?<![\w-])(--[\w-]+)[ \t]+/g;

const FLAG_PIECE = String.raw`"(?:\\.|[^"\\\r\n])*"|'(?:\\.|[^'\\\r\n])*'|"[^\r\n]*|'[^\r\n]*`;

/* adjacent pieces form one word */
const FLAG_VALUE = new RegExp(
  String.raw`(?:${FLAG_PIECE}|(?:\\\s|[^\s"'-])(?:\\\s|[^\s"'])*)(?:${FLAG_PIECE}|\\\s|[^\s"'])*`,
  "y",
);

/* other flags stay scanned for secrets */
function maskFlags(text: string): string {
  let masked = "";
  let copied = 0;

  FLAG_HEAD.lastIndex = 0;

  for (let head = FLAG_HEAD.exec(text); head !== null; head = FLAG_HEAD.exec(text)) {
    const valueAt = head.index + head[0].length;

    FLAG_VALUE.lastIndex = valueAt;

    const value = isCredential((head[1] ?? "").slice(2)) ? FLAG_VALUE.exec(text) : null;

    if (value !== null) {
      masked += `${text.slice(copied, valueAt)}${HIDDEN}`;
      copied = valueAt + value[0].length;
      FLAG_HEAD.lastIndex = copied;
    }
  }

  return masked + text.slice(copied);
}

function maskPrefixed(text: string): string {
  return PREFIXED.reduce((masked, pattern) => masked.replace(pattern, HIDDEN), text);
}

/* a display aid, not a security boundary */
export function withoutSecrets(raw: string): string {
  const steps = [
    (text: string) =>
      text.includes("://")
        ? text.replace(URL, (_, scheme: string, rest: string) => maskUrl(scheme, rest))
        : text,
    (text: string) => text.replace(RAW_HEADER, `$1$2${HIDDEN}`),
    (text: string) => text.replace(BEARER, `$1${HIDDEN}`),
    (text: string) => (text.includes("\\") ? text.replace(ESCAPED, maskEscaped) : text),
    maskListed,
    (text: string) => text.replace(QUOTED, maskQuoted),
    (text: string) => text.replace(KEYED, maskKeyed),
    maskFlags,
    maskPrefixed,
    withoutSecretRuns,
  ];

  return steps.reduce((text, step) => step(text), raw);
}

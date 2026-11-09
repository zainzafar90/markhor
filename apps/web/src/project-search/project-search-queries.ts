export const MAX_QUERY_CHARS = 256;

const SETTLE_MS = 150;
const SHORT_SETTLE_MS = 300;
const SHORT_QUERY_CHARS = 2;

/* raw: line as typed, including in: filter */
export type SearchInput = {
  raw: string;
  caseSensitive: boolean;
  wholeWord: boolean;
  regex: boolean;
  /* search the reference folders, not the chat folder */
  refs?: boolean;
};

export type ParsedQuery = {
  text: string;
  within: string | null;
  caseSensitive: boolean;
  wholeWord: boolean;
  regex: boolean;
  refs?: boolean;
};

export const EMPTY_INPUT: SearchInput = {
  raw: "",
  caseSensitive: false,
  wholeWord: false,
  regex: false,
};

const IN_FILTER = /^\s*in:\s*(\S+)(?:\s+([\s\S]*))?$/;

/* only a leading in:path filters; else text */
export function parseInput(input: SearchInput): ParsedQuery {
  const { raw, ...options } = input;
  const filter = IN_FILTER.exec(raw);

  if (filter === null) {
    return { text: raw, within: null, ...options };
  }

  return { text: filter[2]?.trim() ?? "", within: filter[1] ?? null, ...options };
}

/* null: fine, or nothing typed yet */
export function queryProblem(query: ParsedQuery): string | null {
  if ([...query.text].length > MAX_QUERY_CHARS) {
    return `A search is at most ${MAX_QUERY_CHARS} characters.`;
  }

  if (/[\r\n\0]/.test(query.text)) {
    return "A search is one line of text.";
  }

  return null;
}

export function isSearchable(query: ParsedQuery): boolean {
  return query.text.trim() !== "" && queryProblem(query) === null;
}

/* short queries match nearly everything; wait longer */
export function settleMs(text: string): number {
  return [...text.trim()].length <= SHORT_QUERY_CHARS ? SHORT_SETTLE_MS : SETTLE_MS;
}

export function searchParams(query: ParsedQuery): URLSearchParams {
  const params = new URLSearchParams({ q: query.text });

  if (query.caseSensitive) {
    params.set("case", "true");
  }

  if (query.wholeWord) {
    params.set("word", "true");
  }

  if (query.regex) {
    params.set("regex", "true");
  }

  if (query.within !== null) {
    params.set("in", query.within);
  }

  if (query.refs === true) {
    params.set("refs", "true");
  }

  return params;
}

/* same key, same answer: nothing is sent twice */
export function searchKey(query: ParsedQuery): string {
  return searchParams(query).toString();
}

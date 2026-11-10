import type { PrWrite } from "../../../contract/git/pull-request-write-contract.ts";

const LABEL_CAP = 50;
const LOGIN_CAP = 39;

/* mirrors the server's checks; it still decides */
export function labelProblem(text: string, have: readonly string[]): string | null {
  const name = text.trim();

  if (name === "") {
    return "Type a label name.";
  }

  if (name.length > LABEL_CAP || name.includes(",")) {
    return `A label is at most ${LABEL_CAP} characters and has no commas.`;
  }

  return have.includes(name) ? "That label is already on this pull request." : null;
}

const LOGIN = /^[A-Za-z0-9]+(?:-[A-Za-z0-9]+)*$/;

export function loginProblem(text: string, have: readonly string[], author: string): string | null {
  const login = text.trim().replace(/^@/, "");

  if (login === "") {
    return "Type a GitHub username.";
  }

  if (login.length > LOGIN_CAP || !LOGIN.test(login)) {
    return "That is not a GitHub username.";
  }

  if (login.toLowerCase() === author.toLowerCase()) {
    return "The author cannot review their own pull request.";
  }

  return have.some((each) => each.toLowerCase() === login.toLowerCase())
    ? "That person is already asked to review."
    : null;
}

export function labelWrite(name: string, on: boolean): PrWrite {
  const named = [name.trim()];

  return on
    ? { kind: "labels", add: named, remove: [] }
    : { kind: "labels", add: [], remove: named };
}

export function reviewerWrite(login: string, on: boolean): PrWrite {
  return { kind: "reviewers", logins: [login.trim().replace(/^@/, "")], on };
}

export function suggestions(seen: readonly string[], have: readonly string[]): string[] {
  return seen.filter((name) => !have.includes(name));
}

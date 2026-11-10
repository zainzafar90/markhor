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

/* a team is typed as org/slug */
export function reviewerWrite(typed: string, on: boolean, org: string | null = null): PrWrite {
  const { logins, team_slugs } = splitReviewers(typed, org);

  return team_slugs.length > 0
    ? { kind: "reviewers", logins, team_slugs, on }
    : { kind: "reviewers", logins, on };
}

export function splitReviewers(
  typed: string,
  org: string | null,
): { logins: string[]; team_slugs: string[] } {
  const name = typed.trim().replace(/^@/, "");
  const [owner, slug, ...rest] = name.split("/");

  if (
    slug !== undefined &&
    rest.length === 0 &&
    org !== null &&
    owner?.toLowerCase() === org.toLowerCase()
  ) {
    return { logins: [], team_slugs: [slug] };
  }

  return { logins: [name], team_slugs: [] };
}

/* a team on the header is org/slug */
export function repoOwner(repo: string): string | null {
  const [owner, name, ...rest] = repo.split("/");

  return owner !== undefined && owner !== "" && name !== undefined && rest.length === 0
    ? owner
    : null;
}

export function teamOptions(org: string, teams: readonly { slug: string }[]): string[] {
  return teams.map((team) => `${org}/${team.slug}`);
}

const TEAM_SLUG = /^[a-z0-9_.-]{1,100}$/;

/* team checks as slug, person as login */
export function reviewerProblem(
  typed: string,
  have: readonly string[],
  author: string,
  org: string | null,
): string | null {
  const { team_slugs } = splitReviewers(typed, org);

  if (team_slugs.length === 0) {
    return loginProblem(typed, have, author);
  }

  return TEAM_SLUG.test(team_slugs[0] ?? "") ? null : "That is not a team name.";
}

export function suggestions(seen: readonly string[], have: readonly string[]): string[] {
  return seen.filter((name) => !have.includes(name));
}

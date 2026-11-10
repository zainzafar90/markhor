import { fail, readExact, readUuid } from "../../contract-reader.ts";

/* an org team a pull request can ask */
export type PrTeam = { slug: string; name: string };

/* empty: user owner or refused */
export type PrTeamList = { environment_id: string; org: string; teams: PrTeam[] };

export function readPrTeamList(value: unknown): PrTeamList {
  const list = readExact(value, "pr_teams", ["environment_id", "org", "teams"]);

  return {
    environment_id: readUuid(list, "environment_id"),
    org: list.str("org"),
    teams: list.list("teams").map((team, index) => {
      const row = readExact(team, `pr_teams.teams[${index}]`, ["slug", "name"]);

      return { slug: row.str("slug"), name: row.str("name") };
    }),
  };
}

/* teams already asked; slug is org/slug */
export type PrReviewTeam = { slug: string; name: string };

/* absent from servers that predate it */
export function readReviewTeams(raw: unknown, path: string): PrReviewTeam[] {
  if (raw === undefined) {
    return [];
  }

  if (!Array.isArray(raw)) {
    return fail(path, "expected array");
  }

  return raw.map((team, index) => {
    const row = readExact(team, `${path}[${index}]`, ["slug", "name"]);

    return { slug: row.str("slug"), name: row.str("name") };
  });
}

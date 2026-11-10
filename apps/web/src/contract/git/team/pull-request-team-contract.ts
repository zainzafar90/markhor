import { readExact, readUuid } from "../../contract-reader.ts";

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

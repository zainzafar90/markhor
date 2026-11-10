import type { MockJournal } from "../../mock/mock-journal.ts";
import { ok, type Run, type RunAsync } from "../../mock/mock-reply.ts";
import type { PublishedThemeApi } from "./published-theme-api.ts";
import { PUBLISHED_THEME_NAME, type PublishedThemeBody } from "./published-theme-contract.ts";

export function mockPublishedThemeApi(
  journal: MockJournal,
  read: Run,
  write: RunAsync,
): PublishedThemeApi {
  let shared: PublishedThemeBody | null = null;
  const reply = () => ({
    environment_id: journal.environmentId,
    theme: shared && { ...shared, name: PUBLISHED_THEME_NAME },
  });

  return {
    getPublishedTheme: () => read(() => ok(200, reply())),
    setPublishedTheme: (body) =>
      write(() => {
        shared = body.theme;

        return ok(200, reply());
      }),
  };
}

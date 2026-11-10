import type { PrListLoad } from "../pr-queries.ts";
import type { PrStack } from "../../../contract/git/stack/pull-request-stack-contract.ts";

export function stackFor(pages: readonly PrListLoad[], number: number): PrStack | null {
  const found = pages
    .flatMap((page) => (page.kind === "ok" ? page.list.stacks : []))
    .filter((stack) => stack.items.some((item) => item.number === number));

  return found.reduce<PrStack | null>(
    (best, stack) => (best === null || stack.items.length > best.items.length ? stack : best),
    null,
  );
}

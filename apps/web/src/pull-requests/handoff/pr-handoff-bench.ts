import { registerUpdater } from "../../composer/composer-insert.ts";
import { buildAddressReview } from "./pr-handoff-address-review.ts";
import { comment, header, thread } from "./pr-handoff-fixture.ts";
import { stageHandoff } from "./pr-handoff-stage.ts";

const THREADS = Array.from({ length: 20 }, (_, index) =>
  thread(
    `t${index}`,
    Array.from({ length: 10 }, (_item, at) => comment(`comment ${at} ${"word ".repeat(150)}`)),
  ),
);

/* S30: one staging of 20 threads into an open composer */
export function stageTwentyThreads(): void {
  let text = "my notes";
  const stop = registerUpdater("bench-chat", (change) => {
    text = change(text);
  });

  try {
    stageHandoff("bench-chat", "address-review", buildAddressReview(header(), THREADS));
  } finally {
    stop();
  }

  if (!text.includes("markhor-handoff:address-review")) {
    throw new Error("the hand-off was not staged");
  }
}

import type { PrReactionCount } from "../../contract/git/pull-request-conversation-contract.ts";
import {
  PR_REACTIONS,
  type PrReaction,
  type PrReactionSubject,
  type PrWrite,
} from "../../contract/git/pull-request-write-contract.ts";

export const REACTION_PICKS: readonly { content: PrReaction; glyph: string; label: string }[] = [
  { content: "thumbs_up", glyph: "👍", label: "+1" },
  { content: "thumbs_down", glyph: "👎", label: "-1" },
  { content: "laugh", glyph: "😄", label: "Laugh" },
  { content: "hooray", glyph: "🎉", label: "Hooray" },
  { content: "confused", glyph: "😕", label: "Confused" },
  { content: "heart", glyph: "❤️", label: "Heart" },
  { content: "rocket", glyph: "🚀", label: "Rocket" },
  { content: "eyes", glyph: "👀", label: "Eyes" },
];

export function subjectKey(subject: PrReactionSubject): string {
  return subject.kind === "body" ? "body" : `${subject.kind}:${subject.id}`;
}

export function toggleWrite(
  subject: PrReactionSubject,
  reactions: readonly PrReactionCount[],
  content: PrReaction,
): PrWrite {
  const mine = reactions.some((each) => each.content === content && each.mine);

  return { kind: "reaction", subject, content, on: !mine };
}

/* kinds keep the host's order */
export function withReaction(
  reactions: readonly PrReactionCount[],
  content: PrReaction,
  on: boolean,
): PrReactionCount[] {
  const found = reactions.find((each) => each.content === content);

  if (found?.mine === on || (found === undefined && !on)) {
    return [...reactions];
  }

  const next = { content, count: (found?.count ?? 0) + (on ? 1 : -1), mine: on };
  const rest = reactions.filter((each) => each.content !== content);

  return [...rest, ...(next.count > 0 ? [next] : [])].toSorted(
    (a, b) => PR_REACTIONS.indexOf(a.content) - PR_REACTIONS.indexOf(b.content),
  );
}

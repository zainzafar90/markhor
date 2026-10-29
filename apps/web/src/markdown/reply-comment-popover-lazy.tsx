import { lazy, Suspense, type ComponentProps, type ReactElement } from "react";

const ReplyCommentPopover = lazy(() =>
  import("./reply-comment-popover.tsx").then((module) => ({
    default: module.ReplyCommentPopover,
  })),
);

export function LazyReplyCommentPopover(
  props: ComponentProps<typeof ReplyCommentPopover>,
): ReactElement {
  return (
    <Suspense fallback={null}>
      <ReplyCommentPopover {...props} />
    </Suspense>
  );
}

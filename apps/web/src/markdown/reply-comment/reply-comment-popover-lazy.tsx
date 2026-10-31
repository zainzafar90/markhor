import { lazyPane } from "../../ui/lazy-pane.tsx";

export const LazyReplyCommentPopover = lazyPane(
  () => import("./reply-comment-popover.tsx"),
  (module) => module.ReplyCommentPopover,
);

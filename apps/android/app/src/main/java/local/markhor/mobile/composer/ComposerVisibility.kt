package local.markhor.mobile.composer

import local.markhor.mobile.core.CardStatus
import local.markhor.mobile.core.RunEndKind

/* collapsed only when idle: not focused, empty, nothing staged */
fun composerExpanded(focused: Boolean, text: String, staged: Int): Boolean =
    focused || text.isNotEmpty() || staged > 0

/* chips answer finished replies, not asks or failures */
fun quickReplyOffered(lastEnd: RunEndKind?, status: CardStatus?): Boolean =
    lastEnd != null && lastEnd != RunEndKind.FAILED && status != CardStatus.NEEDS_YOU

/* quick replies: focused, empty, and the run has just finished */
fun quickChipsVisible(focused: Boolean, text: String, staged: Int, running: Boolean, afterRun: Boolean): Boolean =
    focused && text.isEmpty() && staged == 0 && !running && afterRun

/* Stop replaces Send only while running with nothing to send */
fun showsStop(running: Boolean, hasContent: Boolean, stopRunId: String?): Boolean =
    running && !hasContent && stopRunId != null

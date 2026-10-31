package local.markhor.mobile.composer

import local.markhor.mobile.core.CardStatus
import local.markhor.mobile.core.RunEndKind

/* collapsed only when idle */
fun composerExpanded(focused: Boolean, text: String, staged: Int): Boolean =
    focused || text.isNotEmpty() || staged > 0

/* chips answer finished replies, not asks or failures */
fun quickReplyOffered(lastEnd: RunEndKind?, status: CardStatus?): Boolean =
    lastEnd != null && lastEnd != RunEndKind.FAILED && status != CardStatus.NEEDS_YOU

/* chips: focused, empty, run just finished */
fun quickChipsVisible(focused: Boolean, text: String, staged: Int, running: Boolean, afterRun: Boolean): Boolean =
    focused && text.isEmpty() && staged == 0 && !running && afterRun

/* Stop replaces Send only with nothing to send */
fun showsStop(running: Boolean, hasContent: Boolean, stopRunId: String?): Boolean =
    running && !hasContent && stopRunId != null

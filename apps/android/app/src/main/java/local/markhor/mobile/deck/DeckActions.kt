package local.markhor.mobile.deck

import local.markhor.mobile.core.InboxCard

/* Allow is not among them */
class DeckActions(
    val open: (InboxCard) -> Unit,
    val peek: (InboxCard) -> Unit,
    val review: (InboxCard) -> Unit,
    val shelve: (InboxCard) -> Unit,
    val unshelve: (InboxCard) -> Unit,
    val markSeen: (InboxCard) -> Unit,
    val stop: (InboxCard) -> Unit,
)

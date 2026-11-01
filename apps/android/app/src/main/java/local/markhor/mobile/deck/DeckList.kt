/* Derived from Zeron (MIT, © 2026 Wing) */
package local.markhor.mobile.deck

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.CardStatus
import local.markhor.mobile.core.InboxCard
import local.markhor.mobile.core.InboxSnapshot
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText
import local.markhor.mobile.servers.ChatRef
import local.markhor.mobile.servers.ref

@Composable
fun DeckList(
    inbox: InboxSnapshot,
    nowMs: Long,
    actions: DeckActions,
    openRef: ChatRef? = null,
    modifier: Modifier = Modifier,
    onCatchUp: () -> Unit = {},
) {
    val rows = remember(inbox.cards) { deckRows(inbox.cards) }
    var shelfOpen by rememberSaveable { mutableStateOf(false) }

    val state = rememberLazyListState()

    /* row above first card must not push list */
    LaunchedEffect(inbox.away != null) { state.scrollToItem(0) }

    LazyColumn(
        state = state,
        modifier = modifier.navigationBarsPadding(),
        contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 4.dp, bottom = 24.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        inbox.away?.let { away ->
            item(key = "away") { DeckAwayRow(away, onCatchUp) }
        }

        items(rows, key = { it.key }) { row ->
            when (row) {
                is DeckRow.Header -> DeckSectionHeader(row.group.title, row.count)
                is DeckRow.Item -> SwipeCard(row.card, nowMs, false, actions, row.card.ref() == openRef)
            }
        }

        if (inbox.shelf.isNotEmpty()) {
            item(key = "shelf-pill") {
                DeckShelfPill(inbox.shelf.size, shelfOpen) { shelfOpen = !shelfOpen }
            }
        }

        if (shelfOpen) {
            items(inbox.shelf, key = { "shelf:${it.ref().key}" }) { SwipeCard(it, nowMs, true, actions, it.ref() == openRef) }
        } else if (rows.isEmpty()) {
            item(key = "empty") { DeckEmpty(Modifier.fillParentMaxHeight(0.6f)) }
        }
    }
}

@Composable
private fun SwipeCard(card: InboxCard, nowMs: Long, shelved: Boolean, actions: DeckActions, open: Boolean) {
    val primary = if (shelved) {
        SwipeAction("Unshelve", Icon.Inbox) { actions.unshelve(card) }
    } else if (card.status == CardStatus.WORKING) {
        SwipeAction("Stop", Icon.Close) { actions.stop(card) }
    } else {
        SwipeAction("Shelve", Icon.Archive) { actions.shelve(card) }
    }
    val seen = SwipeAction("Mark seen", Icon.Eye) { actions.markSeen(card) }

    DeckSwipe(left = primary, right = seen) {
        DeckCard(
            card = card,
            nowMs = nowMs,
            shelved = shelved,
            open = open,
            onOpen = { actions.open(card) },
            onPeek = { actions.peek(card) },
        )
    }
}

@Composable
private fun DeckSectionHeader(title: String, count: Int) {
    local.markhor.mobile.design.ZText(
        "$title · $count",
        local.markhor.mobile.design.TextKind.MetaStrong,
        Design.colors.muted,
        Modifier.padding(start = 4.dp, top = 10.dp),
    )
}

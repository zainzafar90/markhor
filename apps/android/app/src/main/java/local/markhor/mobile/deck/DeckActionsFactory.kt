package local.markhor.mobile.deck

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import local.markhor.mobile.app.Sheet
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.markSeen
import local.markhor.mobile.app.shelve
import local.markhor.mobile.app.unshelve
import local.markhor.mobile.core.AskKind
import local.markhor.mobile.core.InboxCard
import local.markhor.mobile.design.Haptic
import local.markhor.mobile.design.LocalHaptics
import local.markhor.mobile.servers.ChatRef
import local.markhor.mobile.servers.ref

@Composable
fun rememberActions(model: MarkhorModel, onSheet: (Sheet) -> Unit, onChat: (ChatRef) -> Unit, flash: (String) -> Unit): DeckActions {
    val scope = rememberCoroutineScope()
    val haptics = LocalHaptics.current

    return remember(model, haptics) {
        val review = { card: InboxCard -> onSheet(reviewSheet(card)) }

        DeckActions(
            open = { card -> onChat(card.ref()) },
            peek = { card -> onSheet(Sheet.Peek(card.ref())) },
            review = review,
            shelve = { card -> run(scope, flash, haptics::play) { model.shelve(card.ref()) }.also { onSheet(Sheet.None) } },
            unshelve = { card -> run(scope, flash, haptics::play) { model.unshelve(card.ref()) }.also { onSheet(Sheet.None) } },
            stop = { card -> onSheet(Sheet.Stop(card.ref())) },
            markSeen = { card -> run(scope, flash, haptics::play) { model.markSeen(card.ref()) }.also { onSheet(Sheet.None) } },
        )
    }
}

fun reviewSheet(card: InboxCard): Sheet = when (card.ask?.kind) {
    AskKind.APPROVAL -> Sheet.Approval(card.ref())
    AskKind.QUESTION -> Sheet.Question(card.ref())
    null -> Sheet.Peek(card.ref())
}

private fun run(
    scope: CoroutineScope,
    flash: (String) -> Unit,
    play: (Haptic) -> Unit,
    work: suspend () -> Result<Unit>,
) {
    scope.launch {
        work()
            .onSuccess { play(Haptic.Tick) }
            .onFailure { flash(failureText(it)) }
    }
}

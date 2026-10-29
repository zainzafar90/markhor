package local.zenro.mobile.deck

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import local.zenro.mobile.app.Sheet
import local.zenro.mobile.app.ZenroModel
import local.zenro.mobile.core.AskKind
import local.zenro.mobile.core.InboxCard
import local.zenro.mobile.design.Haptic
import local.zenro.mobile.design.LocalHaptics

@Composable
fun rememberActions(model: ZenroModel, onSheet: (Sheet) -> Unit, flash: (String) -> Unit): DeckActions {
    val scope = rememberCoroutineScope()
    val haptics = LocalHaptics.current

    return remember(model, haptics) {
        val review = { card: InboxCard -> onSheet(reviewSheet(card)) }

        DeckActions(
            open = { card -> if (card.ask != null) review(card) else onSheet(Sheet.Peek(card.id)) },
            peek = { card -> onSheet(Sheet.Peek(card.id)) },
            review = review,
            shelve = { card -> run(scope, flash, haptics::play) { model.shelve(card.id) }.also { onSheet(Sheet.None) } },
            unshelve = { card -> run(scope, flash, haptics::play) { model.unshelve(card.id) }.also { onSheet(Sheet.None) } },
            stop = { card -> onSheet(Sheet.Stop(card.id)) },
            markSeen = { card -> run(scope, flash, haptics::play) { model.markSeen(card.id) }.also { onSheet(Sheet.None) } },
        )
    }
}

fun reviewSheet(card: InboxCard): Sheet = when (card.ask?.kind) {
    AskKind.APPROVAL -> Sheet.Approval(card.id)
    AskKind.QUESTION -> Sheet.Question(card.id)
    null -> Sheet.Peek(card.id)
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

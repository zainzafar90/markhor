package local.markhor.mobile.deck

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import local.markhor.mobile.core.CardStatus
import local.markhor.mobile.core.InboxCard
import local.markhor.mobile.design.Haptic
import local.markhor.mobile.design.LocalHaptics

/* one key per ask, so a re-sent snapshot does not buzz twice */
fun askKeys(cards: List<InboxCard>): Set<String> =
    cards.filter { it.status == CardStatus.NEEDS_YOU }.map { "${it.id}:${it.waitingSinceMs}" }.toSet()

fun freshAsks(seen: Set<String>, cards: List<InboxCard>): Set<String> = askKeys(cards) - seen

/* warning haptic for an ask that appears while the app is open */
@Composable
fun NewAskHaptics(cards: List<InboxCard>) {
    val haptics = LocalHaptics.current
    val seen = remember { mutableStateOf<Set<String>?>(null) }

    LaunchedEffect(cards) {
        val before = seen.value

        if (before != null && freshAsks(before, cards).isNotEmpty()) {
            haptics.play(Haptic.Warning)
        }

        seen.value = (before ?: emptySet()) + askKeys(cards)
    }
}

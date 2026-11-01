package local.markhor.mobile.deck

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.stopRun
import local.markhor.mobile.core.InboxCard
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.Haptic
import local.markhor.mobile.design.LocalHaptics
import local.markhor.mobile.design.SheetHeader
import local.markhor.mobile.design.ZButton
import local.markhor.mobile.design.ZSheet
import local.markhor.mobile.servers.ref

/* stopping needs a second tap */
@Composable
fun DeckStopSheet(model: MarkhorModel, card: InboxCard, flash: (String) -> Unit, onClose: () -> Unit) {
    val scope = rememberCoroutineScope()
    val haptics = LocalHaptics.current
    var busy by remember { mutableStateOf(false) }

    ZSheet(onClose) {
        SheetHeader("Stop this run?", card.title, onClose)

        Row(
            Modifier.padding(horizontal = 20.dp).padding(bottom = 20.dp).navigationBarsPadding(),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            ZButton("Cancel", ButtonKind.Secondary, onClose, Modifier.weight(1f))
            ZButton(
                "Stop",
                ButtonKind.Primary,
                {
                    busy = true
                    scope.launch {
                        model.stopRun(card.ref())
                            .onSuccess { haptics.play(Haptic.Allow) }
                            .onFailure { flash(failureText(it)) }
                        onClose()
                    }
                },
                Modifier.weight(1f),
                enabled = !busy,
            )
        }
    }
}

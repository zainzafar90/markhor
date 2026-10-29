package local.zenro.mobile.deck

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
import local.zenro.mobile.app.ZenroModel
import local.zenro.mobile.core.InboxCard
import local.zenro.mobile.design.ButtonKind
import local.zenro.mobile.design.Haptic
import local.zenro.mobile.design.LocalHaptics
import local.zenro.mobile.design.SheetHeader
import local.zenro.mobile.design.ZButton
import local.zenro.mobile.design.ZSheet

/* stopping needs a second tap; failures surface in the inbox banner */
@Composable
fun DeckStopSheet(model: ZenroModel, card: InboxCard, flash: (String) -> Unit, onClose: () -> Unit) {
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
                        model.stopRun(card.id)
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

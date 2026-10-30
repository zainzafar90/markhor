package local.markhor.mobile.deck

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.AwaySummary
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZButton
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.flatPanel

/* S11: tops the inbox after a long break */
@Composable
fun DeckAwayRow(away: AwaySummary, onCatchUp: () -> Unit) {
    val colors = Design.colors

    Row(
        Modifier.fillMaxWidth().flatPanel(colors.panel).padding(start = 14.dp, end = 10.dp, top = 10.dp, bottom = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Column(Modifier.weight(1f)) {
            ZText(awayRowText(away), TextKind.Card, colors.text)
            ZText(awayDetailText(away), TextKind.MonoMeta, colors.muted)
        }

        ZButton("Catch up", ButtonKind.Secondary, onCatchUp)
    }
}

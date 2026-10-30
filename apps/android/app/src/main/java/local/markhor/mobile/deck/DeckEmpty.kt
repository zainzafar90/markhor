package local.markhor.mobile.deck

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText

@Composable
fun DeckEmpty(modifier: Modifier = Modifier) {
    val colors = Design.colors

    Column(
        modifier.fillMaxSize().padding(32.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp, Alignment.CenterVertically),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        ZIcon(Icon.Inbox, colors.faint, size = 28.dp)
        ZText("Nothing needs you", TextKind.BodyStrong, colors.text)
        ZText("Agents that need an answer, fail or finish show up here.", TextKind.Meta, colors.muted)
    }
}

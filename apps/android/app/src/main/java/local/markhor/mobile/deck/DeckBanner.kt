package local.markhor.mobile.deck

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.CardStatus
import local.markhor.mobile.core.ConnectionState
import local.markhor.mobile.core.InboxSnapshot
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.StatusRing
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.flatPanel
import local.markhor.mobile.servers.offlineServersText

/* one quiet line for the most important caveat */
fun bannerText(inbox: InboxSnapshot, notice: String?): String? = when {
    notice != null -> notice
    inbox.offlineServers.isNotEmpty() -> offlineServersText(inbox.offlineServers)
    inbox.connection == ConnectionState.OFFLINE -> "Offline. Showing the last saved inbox."
    inbox.connection == ConnectionState.RECONNECTING -> "Reconnecting…"
    inbox.updating -> "Updating…"
    inbox.serverNewer -> "This server is newer than the app."
    else -> null
}

@Composable
fun DeckBanner(text: String) {
    val colors = Design.colors

    Row(
        Modifier.padding(horizontal = 16.dp, vertical = 6.dp).fillMaxWidth().flatPanel(colors.raised).padding(12.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        StatusRing(CardStatus.IDLE, null, true, colors.raised)
        ZText(text, TextKind.Meta, colors.muted)
    }
}

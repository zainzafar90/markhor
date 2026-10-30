package local.markhor.mobile.deck

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.layout.Spacer
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.ConnectionState
import local.markhor.mobile.core.UsageIsland
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.IconTap
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText
import local.markhor.mobile.usage.UsageIsland

@Composable
fun DeckHeader(
    island: UsageIsland?,
    connection: ConnectionState,
    onUsage: () -> Unit,
    onNewChat: () -> Unit,
    onSettings: () -> Unit,
) {
    Row(
        Modifier.fillMaxWidth().padding(start = 20.dp, end = 8.dp, top = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        ZText("Inbox", TextKind.Title, Design.colors.text, Modifier.weight(1f))

        if (island != null) {
            UsageIsland(island, onUsage)
        }

        ConnectionDot(connection)
        IconTap(Icon.Plus, "New chat", onNewChat)
        IconTap(Icon.Settings, "Settings", onSettings)
    }
}

fun connectionWord(state: ConnectionState): String = when (state) {
    ConnectionState.CONNECTED -> "Connected"
    ConnectionState.CONNECTING, ConnectionState.RECONNECTING -> "Reconnecting"
    ConnectionState.OFFLINE, ConnectionState.SUSPENDED -> "Offline"
    ConnectionState.UNPAIRED -> "Not paired"
}

@Composable
private fun ConnectionDot(state: ConnectionState) {
    val colors = Design.colors
    val tone: Color = when (state) {
        ConnectionState.CONNECTED -> colors.done
        ConnectionState.CONNECTING, ConnectionState.RECONNECTING -> colors.needsYou
        else -> colors.faint
    }

    Spacer(
        Modifier
            .size(8.dp)
            .background(tone, CircleShape)
            .semantics { contentDescription = connectionWord(state) },
    )
}

package local.markhor.mobile.app

import android.os.Build
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.ConnectionState
import local.markhor.mobile.core.ServerSummary
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText
import local.markhor.mobile.servers.ServerKind
import local.markhor.mobile.servers.StatusTone
import local.markhor.mobile.servers.serverKind
import local.markhor.mobile.servers.statusTone
import local.markhor.mobile.servers.statusWord

@Composable
fun ServersGroup(model: MarkhorModel, onServer: (String) -> Unit, onAdd: () -> Unit) {
    val servers by model.serverList.collectAsState()

    SettingsGroup("Servers") {
        servers.forEach { ServerRow(it) { onServer(it.id) } }
        UnreadableRow(model)
        LinkRow("Add server", onAdd)
        ValueRow("This phone", Build.MODEL)
    }
}

@Composable
private fun ServerRow(server: ServerSummary, onClick: () -> Unit) {
    val colors = Design.colors
    val icon = if (serverKind(server.name, server.host) == ServerKind.Laptop) Icon.Laptop else Icon.Server

    Row(
        Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp).clickable(role = Role.Button, onClick = onClick).padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        ZIcon(icon, colors.muted, size = 18.dp)
        ZText(server.name, TextKind.Body, colors.text, Modifier.weight(1f), maxLines = 1)
        StatusPill(server.connection)
        ZIcon(Icon.ChevronRight, colors.faint, size = 18.dp)
    }
}

@Composable
fun StatusPill(state: ConnectionState) {
    val tone = toneColor(statusTone(state))

    Row(
        Modifier.clip(CircleShape).background(tone.copy(alpha = 0.14f)).padding(horizontal = 10.dp, vertical = 5.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        Spacer(Modifier.size(6.dp).background(tone, CircleShape))
        ZText(statusWord(state), TextKind.MetaStrong, tone, maxLines = 1)
    }
}

@Composable
private fun toneColor(tone: StatusTone): Color = with(Design.colors) {
    when (tone) {
        StatusTone.Good -> done
        StatusTone.Warn -> needsYou
        StatusTone.Bad -> failed
        StatusTone.Quiet -> faint
    }
}

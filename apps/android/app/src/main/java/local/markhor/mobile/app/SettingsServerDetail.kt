package local.markhor.mobile.app

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.IconTap
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText
import local.markhor.mobile.schedule.ScheduleFeed
import local.markhor.mobile.schedule.ScheduleScreen

/* one server: address, status, unpair */
@Composable
fun SettingsServerDetail(model: MarkhorModel, serverId: String, onBack: () -> Unit, onRemoved: () -> Unit) {
    val servers by model.serverList.collectAsState()
    val server = servers.firstOrNull { it.id == serverId }
    var schedules by remember { mutableStateOf(false) }

    /* a server lost meanwhile leaves this screen */
    LaunchedEffect(server == null) {
        if (server == null) {
            onBack()
        }
    }

    if (schedules) {
        ScheduleScreen(remember(serverId) { ScheduleFeed(model, model.bind(serverId)) }, onBack = { schedules = false })
        return
    }

    Row(Modifier.padding(start = 8.dp, top = 4.dp), verticalAlignment = Alignment.CenterVertically) {
        IconTap(Icon.ChevronLeft, "Back", onBack)
        ZText(server?.name ?: "Server", TextKind.Title, Design.colors.text, maxLines = 1)
    }

    if (server == null) {
        return
    }

    Column(
        Modifier.padding(horizontal = 20.dp).padding(bottom = 24.dp).navigationBarsPadding(),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        SettingsGroup("Server") {
            ValueRow("Address", server.host)
            Row(
                Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp).padding(horizontal = 14.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                ZText("Status", TextKind.Body, Design.colors.text, Modifier.weight(1f))
                StatusPill(server.connection)
            }
        }

        SettingsGroup("Automation") { LinkRow("Schedules") { schedules = true } }

        UnpairRow(server.name, model, serverId, onRemoved)
    }
}

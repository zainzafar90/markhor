package local.markhor.mobile.app

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.ChangeScope
import local.markhor.mobile.core.CoreException
import local.markhor.mobile.core.ServerSummary
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZButton
import local.markhor.mobile.design.ZText

/* shown only while a server cannot be read */
@Composable
fun UnreadableRow(model: MarkhorModel) {
    val colors = Design.colors
    val servers by model.serverList.collectAsState()
    var confirming by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    val count = model.unreadableCount(servers)

    if (count == 0 && error == null) {
        return
    }

    Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        error?.let { ZText(it, TextKind.Meta, colors.failed) }

        if (!confirming) {
            if (count > 0) {
                ZButton("Clear unreadable servers ($count)", ButtonKind.Secondary, { confirming = true })
            }
            return@Column
        }

        ZText("Clear unreadable servers?", TextKind.BodyStrong, colors.text)
        ZText("Their pairing and any unsent messages are dropped from this phone.", TextKind.Body, colors.muted)

        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            ZButton("Cancel", ButtonKind.Secondary, { confirming = false }, Modifier.weight(1f))
            ZButton(
                "Clear",
                ButtonKind.Primary,
                {
                    error = model.clearUnreadable().exceptionOrNull()?.let { "Could not clear the servers." }
                    confirming = false
                },
                Modifier.weight(1f),
            )
        }
    }
}

/* servers re-reads the count when the list changes */
@Suppress("UNUSED_PARAMETER")
private fun MarkhorModel.unreadableCount(servers: List<ServerSummary>): Int = core?.unreadableServerCount()?.toInt() ?: 0

private fun MarkhorModel.clearUnreadable(): Result<Unit> {
    val held = core ?: return Result.failure(IllegalStateException("not started"))

    return try {
        held.clearUnreadableServers()
        pull(ChangeScope.CONNECTION)
        Result.success(Unit)
    } catch (error: CoreException) {
        logFailure("clear-unreadable", error)
        Result.failure(error)
    }
}

package local.markhor.mobile.chat

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.ChatHeader
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.IconTap
import local.markhor.mobile.design.StatusRing
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZButton
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.agentLabel

@Composable
fun ChatTopBar(header: ChatHeader?, onBack: () -> Unit, onStop: () -> Unit, showBack: Boolean = true, onChanges: (() -> Unit)? = null, onFiles: (() -> Unit)? = null) {
    val colors = Design.colors

    Column(Modifier.fillMaxWidth().background(colors.ground)) {
        Row(Modifier.fillMaxWidth().padding(end = 12.dp), verticalAlignment = Alignment.CenterVertically) {
            if (showBack) {
                IconTap(Icon.ChevronLeft, "Back", onBack)
            } else {
                Spacer(Modifier.padding(start = 16.dp))
            }

            Column(Modifier.weight(1f).padding(end = 8.dp)) {
                ZText(header?.title ?: "Chat", TextKind.BodyStrong, colors.text, maxLines = 1)
                header?.let { ZText(subtitle(it), TextKind.Meta, colors.muted, maxLines = 1) }
            }

            if (header != null) {
                HeaderTrailing(header, onStop, onChanges, onFiles)
            }
        }

        if (header?.updating == true) {
            ZText("Updating…", TextKind.Caption, colors.faint, Modifier.padding(start = 16.dp, bottom = 4.dp))
        }

        Spacer(Modifier.fillMaxWidth().height(1.dp).background(colors.line))
    }
}

fun subtitle(header: ChatHeader): String =
    listOfNotNull(header.projectName, agentLabel(header.agent)).joinToString(" · ")

@Composable
private fun HeaderTrailing(header: ChatHeader, onStop: () -> Unit, onChanges: (() -> Unit)?, onFiles: (() -> Unit)?) {
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        StatusRing(header.status, null, false, Design.colors.ground)
        header.contextPercent?.let { ChatContextRing(it.toInt()) }

        onFiles?.let { IconTap(Icon.Folder, "Files", it) }
        onChanges?.let { IconTap(Icon.GitBranch, "Changes", it) }

        if (header.running && header.stopAvailable) {
            ZButton("Stop", ButtonKind.Secondary, onStop, Modifier.height(36.dp))
        }
    }
}

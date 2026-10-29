package local.zenro.mobile.chat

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
import local.zenro.mobile.core.ChatHeader
import local.zenro.mobile.design.AgentMark
import local.zenro.mobile.design.ButtonKind
import local.zenro.mobile.design.Design
import local.zenro.mobile.design.Icon
import local.zenro.mobile.design.IconTap
import local.zenro.mobile.design.StatusRing
import local.zenro.mobile.design.TextKind
import local.zenro.mobile.design.ZText
import local.zenro.mobile.design.ZButton

@Composable
fun ChatTopBar(header: ChatHeader?, onBack: () -> Unit, onStop: () -> Unit) {
    val colors = Design.colors

    Column(Modifier.fillMaxWidth().background(colors.ground)) {
        Row(Modifier.fillMaxWidth().padding(end = 12.dp), verticalAlignment = Alignment.CenterVertically) {
            IconTap(Icon.ChevronLeft, "Back", onBack)

            Column(Modifier.weight(1f)) {
                header?.projectName?.let { ZText("$it ›", TextKind.Meta, colors.muted, maxLines = 1) }
                ZText(header?.title ?: "Chat", TextKind.Card, colors.text, maxLines = 1)
            }

            if (header != null) {
                HeaderTrailing(header, onStop)
            }
        }

        if (header?.updating == true) {
            ZText("Updating…", TextKind.Caption, colors.faint, Modifier.padding(start = 16.dp, bottom = 4.dp))
        }

        Spacer(Modifier.fillMaxWidth().height(1.dp).background(colors.line))
    }
}

@Composable
private fun HeaderTrailing(header: ChatHeader, onStop: () -> Unit) {
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        StatusRing(ringStatus(header), null, false, Design.colors.ground)
        header.contextPercent?.let { ChatContextRing(it.toInt()) }
        AgentMark(header.agent)

        if (header.stopAvailable) {
            StopPill(onStop)
        }
    }
}

@Composable
private fun StopPill(onClick: () -> Unit) {
    ZButton("Stop", ButtonKind.Secondary, onClick, Modifier.height(36.dp))
}

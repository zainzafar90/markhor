package local.markhor.mobile.chat

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.RowBody
import local.markhor.mobile.core.ToolLine
import local.markhor.mobile.core.ToolStatus
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText

@Composable
fun ChatToolGroupRow(body: RowBody.ToolGroup, actions: ChatRowActions) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.card.dp)

    Column(Modifier.fillMaxWidth().clip(shape).background(colors.panel, shape).border(1.dp, colors.line, shape)) {
        ZText(body.title, TextKind.MetaStrong, colors.muted, Modifier.padding(start = 12.dp, top = 8.dp, end = 12.dp), maxLines = 1)

        body.tools.forEach { ToolLineView(it) { actions.tool(it.key) } }
    }
}

@Composable
private fun ToolLineView(line: ToolLine, onClick: () -> Unit) {
    val colors = Design.colors

    Row(
        Modifier.fillMaxWidth().defaultMinSize(minHeight = 32.dp).clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = 12.dp, vertical = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        ToolMark(line.status)
        ZText(line.name, TextKind.MonoMeta, colors.text, maxLines = 1)
        ZText(line.summary, TextKind.MonoMeta, colors.muted, Modifier.weight(1f), maxLines = 1)
    }
}

@Composable
private fun ToolMark(status: ToolStatus) {
    val colors = Design.colors

    when (status) {
        ToolStatus.RUNNING -> Box(Modifier.size(14.dp), Alignment.Center) { Box(Modifier.size(6.dp).background(colors.working, CircleShape)) }
        ToolStatus.DONE -> ZIcon(Icon.Check, colors.done, size = 14.dp)
        ToolStatus.FAILED -> ZIcon(Icon.Close, colors.failed, size = 14.dp)
    }
}

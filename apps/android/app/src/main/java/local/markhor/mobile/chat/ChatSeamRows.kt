package local.markhor.mobile.chat

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.RowBody
import local.markhor.mobile.core.RunEndKind
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

@Composable
fun ChatRunEndRow(body: RowBody.RunEnd) {
    val colors = Design.colors
    val tone = when (body.kind) {
        RunEndKind.COMPLETED -> colors.done
        RunEndKind.FAILED -> colors.failed
        RunEndKind.STOPPED -> colors.faint
    }

    Seam(body.label, tone, null)
}

@Composable
fun ChatSeamRow(label: String, onClick: (() -> Unit)?) {
    Seam(label, Design.colors.faint, onClick)
}

@Composable
fun ChatNoticeRow(text: String) {
    ZText(text, TextKind.Meta, Design.colors.muted, Modifier.fillMaxWidth().padding(horizontal = 12.dp))
}

@Composable
private fun Seam(label: String, tone: androidx.compose.ui.graphics.Color, onClick: (() -> Unit)?) {
    val tap = if (onClick != null) Modifier.clickable(onClick = onClick) else Modifier

    Row(Modifier.fillMaxWidth().then(tap).padding(vertical = 4.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        Spacer(Modifier.weight(1f).height(1.dp).background(Design.colors.line))
        ZText(label, TextKind.Meta, tone, maxLines = 1)
        Spacer(Modifier.weight(1f).height(1.dp).background(Design.colors.line))
    }
}

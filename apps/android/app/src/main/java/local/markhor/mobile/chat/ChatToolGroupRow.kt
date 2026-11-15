package local.markhor.mobile.chat

import androidx.compose.foundation.background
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
import androidx.compose.foundation.text.BasicText
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.RowBody
import local.markhor.mobile.core.StepImages
import local.markhor.mobile.core.ToolLine
import local.markhor.mobile.core.ToolStatus
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.styleOf

@Composable
fun ChatToolGroupRow(key: String, body: RowBody.ToolGroup, actions: ChatRowActions) {
    val open = actions.toolGroupOpen(key)
    val summary = toolGroupSummary(body.title, body.tools)
    val single = body.tools.size == 1

    Column(Modifier.fillMaxWidth().padding(vertical = 2.dp)) {
        StepHead(summary, open, single, if (open && !single) null else body.images, actions) { actions.toggleToolGroup(key) }

        if (open) {
            Column(Modifier.padding(start = 22.dp, bottom = 4.dp)) {
                body.tools.forEach { ToolLineView(it) { actions.tool(it.key) } }
            }
        }
    }
}

@Composable
private fun StepHead(
    summary: ToolGroupSummary,
    open: Boolean,
    single: Boolean,
    images: StepImages?,
    actions: ChatRowActions,
    onToggle: () -> Unit,
) {
    val colors = Design.colors
    val label = summary.accessibleLabel(open)

    Row(
        Modifier.fillMaxWidth().defaultMinSize(minHeight = 35.dp)
            .semantics { stateDescription = if (open) "expanded" else "collapsed" }
            .clickable(role = Role.Button, onClick = onToggle)
            .padding(vertical = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.size(16.dp), Alignment.Center) {
            if (summary.working && !open) {
                CircularProgressIndicator(Modifier.size(12.dp), colors.muted, 1.5.dp)
            } else {
                ZIcon(summary.icon, colors.muted, size = 14.dp)
            }
        }

        BasicText(
            stepHeadText(clipStepText(headText(summary, open)), summary.failed, colors.failed),
            Modifier.weight(1f).clearAndSetSemantics { contentDescription = label },
            style = styleOf(TextKind.Meta, colors.muted),
            maxLines = if (single) 1 else 2,
            overflow = TextOverflow.Ellipsis,
        )

        images?.let { ChatStepThumbs(it, actions) }
        ZIcon(if (open) Icon.ChevronDown else Icon.ChevronRight, colors.faint, size = 12.dp)
    }
}

/* failed mark follows the last word */
private fun stepHeadText(text: String, failed: Boolean, failure: Color) =
    buildAnnotatedString {
        append(text)

        if (failed) {
            withStyle(SpanStyle(color = failure)) { append(" ×") }
        }
    }

/* keeps the mark and chevron in view */
fun clipStepText(text: String, limit: Int = 90): String =
    if (text.length <= limit) text else text.take(limit).trimEnd() + "…"

@Composable
private fun ToolLineView(line: ToolLine, onClick: () -> Unit) {
    val colors = Design.colors

    Row(
        Modifier.fillMaxWidth().defaultMinSize(minHeight = 32.dp).clickable(role = Role.Button, onClick = onClick)
            .padding(vertical = 6.dp),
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

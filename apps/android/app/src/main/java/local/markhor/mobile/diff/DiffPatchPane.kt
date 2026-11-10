package local.markhor.mobile.diff

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicText
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.DiffFileView
import local.markhor.mobile.core.DiffLine
import local.markhor.mobile.core.DiffLineKind
import local.markhor.mobile.core.DiffPatchView
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.LocalDiffColours
import local.markhor.mobile.design.diffAdd
import local.markhor.mobile.design.diffRemove
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.styleOf

@Composable
fun DiffPatchPane(file: DiffFileView, problem: String?, onBack: () -> Unit) {
    val colors = Design.colors

    Column(Modifier.fillMaxWidth().navigationBarsPadding()) {
        Row(
            Modifier.fillMaxWidth().clickable(onClick = onBack).padding(horizontal = 20.dp, vertical = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            ZIcon(Icon.ChevronLeft, colors.text, size = 18.dp)
            ZText(file.path, TextKind.MetaStrong, colors.text, Modifier.padding(start = 8.dp), maxLines = 2)
        }

        Hairline()
        problem?.let { DiffNote(it, colors.failed) }

        val note = patchNote(file.patch)
        val patch = file.patch

        if (note != null) {
            DiffNote(note, colors.muted)
        } else if (patch is DiffPatchView.Text) {
            DiffLines(patch.lines)
        }
    }
}

/* one shared scroll state keeps every row aligned */
@Composable
private fun DiffLines(lines: List<DiffLine>) {
    val scroll = rememberScrollState()
    val measurer = rememberTextMeasurer()
    val density = LocalDensity.current
    val glyph = remember(density) { with(density) { measurer.measure("0", styleOf(TextKind.MonoMeta, Color.Black)).size.width.toDp() } }
    val rowWidth = remember(lines, glyph) { glyph * ((lines.maxOfOrNull { tabsToSpaces(it.text).length } ?: 0) + 2) + 24.dp }

    LazyColumn(Modifier.fillMaxWidth()) {
        itemsIndexed(lines) { _, line ->
            Row(Modifier.fillMaxWidth().horizontalScroll(scroll)) {
                BasicText(
                    tabsToSpaces(line.text).ifEmpty { " " },
                    Modifier.width(rowWidth).background(tint(line.kind)).padding(horizontal = 12.dp),
                    style = styleOf(TextKind.MonoMeta, foreground(line.kind)),
                    softWrap = false,
                )
            }
        }
    }
}

@Composable
private fun foreground(kind: DiffLineKind): Color = when (kind) {
    DiffLineKind.ADD -> diffAdd(LocalDiffColours.current, Design.colors.done)
    DiffLineKind.REMOVE -> diffRemove(LocalDiffColours.current, Design.colors.failed)
    DiffLineKind.HUNK -> Design.colors.working
    DiffLineKind.META -> Design.colors.muted
    DiffLineKind.CONTEXT -> Design.colors.text
}

@Composable
private fun tint(kind: DiffLineKind): Color = when (kind) {
    DiffLineKind.ADD -> diffAdd(LocalDiffColours.current, Design.colors.done).copy(alpha = 0.12f)
    DiffLineKind.REMOVE -> diffRemove(LocalDiffColours.current, Design.colors.failed).copy(alpha = 0.12f)
    else -> Color.Transparent
}

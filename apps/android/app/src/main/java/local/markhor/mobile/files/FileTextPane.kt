package local.markhor.mobile.files

import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicText
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.ask.Load
import local.markhor.mobile.chat.failureMessage
import local.markhor.mobile.core.FileBody
import local.markhor.mobile.core.FileView
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.styleOf
import local.markhor.mobile.diff.DiffNote
import local.markhor.mobile.diff.Hairline
import local.markhor.mobile.diff.sizeText
import local.markhor.mobile.servers.ChatRef

/* fetches on open and on pull-to-refresh only */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun FileTextPane(model: MarkhorModel, ref: ChatRef, path: String, onBack: () -> Unit) {
    val colors = Design.colors
    val scope = rememberCoroutineScope()
    val generation = remember(path) { LoadGeneration() }
    var load by remember(path) { mutableStateOf<Load<FileView>>(Load.Loading) }
    var problem by remember(path) { mutableStateOf<String?>(null) }
    var refreshing by remember(path) { mutableStateOf(false) }
    val reload: suspend () -> Boolean = {
        val mine = generation.begin()

        model.chatFile(ref, path)
            .onSuccess { if (generation.isLatest(mine)) { load = Load.Ready(it); problem = null } }
            .onFailure { failure ->
                val message = failureMessage(failure)

                if (generation.isLatest(mine)) {
                    if (load is Load.Ready) problem = message else load = Load.Failed(message)
                }
            }

        generation.isLatest(mine)
    }

    LaunchedEffect(path) { reload() }

    Column(Modifier.fillMaxWidth().navigationBarsPadding()) {
        Row(
            Modifier.fillMaxWidth().clickable(onClick = onBack).padding(horizontal = 20.dp, vertical = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            ZIcon(Icon.ChevronLeft, colors.text, size = 18.dp)
            ZText(path, TextKind.MetaStrong, colors.text, Modifier.padding(start = 8.dp), maxLines = 2)
        }

        Hairline()

        PullToRefreshBox(
            isRefreshing = refreshing,
            onRefresh = { scope.launch { refreshing = true; if (reload()) refreshing = false } },
            modifier = Modifier.fillMaxWidth().weight(1f, fill = false),
        ) {
            when (val state = load) {
                Load.Loading -> DiffNote("Loading…", colors.muted)
                is Load.Failed -> DiffNote(state.message, colors.failed)
                is Load.Ready -> {
                    problem?.let { DiffNote(it, colors.failed) }
                    FileBodyView(state.value, path)
                }
            }
        }
    }
}

@Composable
private fun FileBodyView(file: FileView, path: String) {
    val colors = Design.colors
    val muted = colors.muted

    when (val body = file.body) {
        FileBody.Binary -> DiffNote("This file is not text, so it cannot be shown here.", muted)
        is FileBody.TooLarge -> DiffNote("This file is too large to show here (${sizeText(body.bytes)}).", muted)
        is FileBody.Text -> {
            if (body.cut) DiffNote("Showing the first ${body.lines.size} lines.", muted)
            val shown = remember(file, colors) { colouredLines(body.lines, path, colors) }

            FileLines(shown)
        }
    }
}

/* one shared scroll state keeps every row aligned */
@Composable
private fun FileLines(lines: List<AnnotatedString>) {
    val scroll = rememberScrollState()
    val measurer = rememberTextMeasurer()
    val density = LocalDensity.current
    val glyph = remember(density) { with(density) { measurer.measure("0", styleOf(TextKind.MonoMeta, Color.Black)).size.width.toDp() } }
    val rowWidth = remember(lines, glyph) { glyph * ((lines.maxOfOrNull { it.length } ?: 0) + 2) + 24.dp }

    LazyColumn(Modifier.fillMaxWidth()) {
        itemsIndexed(lines) { _, line ->
            Row(Modifier.fillMaxWidth().horizontalScroll(scroll)) {
                BasicText(
                    line.ifEmpty { AnnotatedString(" ") },
                    Modifier.width(rowWidth).padding(horizontal = 12.dp),
                    style = styleOf(TextKind.MonoMeta, Design.colors.text),
                    softWrap = false,
                )
            }
        }
    }
}

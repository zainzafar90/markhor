package local.markhor.mobile.files

import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.background
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.layout.size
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

/* fetches on open, refresh and pull only */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun FileTextPane(model: MarkhorModel, ref: ChatRef, path: String, onBack: () -> Unit) {
    val colors = Design.colors
    val scope = rememberCoroutineScope()
    val generation = remember(path) { LoadGeneration() }
    var load by remember(path) { mutableStateOf<Load<FileView>>(Load.Loading) }
    var problem by remember(path) { mutableStateOf<String?>(null) }
    var refreshing by remember(path) { mutableStateOf(false) }
    var finding by remember(path) { mutableStateOf(false) }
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
        Row(Modifier.fillMaxWidth().padding(start = 20.dp, end = 8.dp), verticalAlignment = Alignment.CenterVertically) {
            Row(
                Modifier.weight(1f).clickable(onClick = onBack).padding(vertical = 12.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                ZIcon(Icon.ChevronLeft, colors.text, size = 18.dp)
                ZText(path, TextKind.MetaStrong, colors.text, Modifier.padding(start = 8.dp), maxLines = 2)
            }
            HeaderAction(Icon.Search, "Find in file") { finding = !finding }
            HeaderAction(Icon.Refresh, "Refresh file") {
                if (!refreshing) scope.launch { refreshing = true; if (reload()) refreshing = false }
            }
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
                    FileBodyView(state.value, path, finding)
                }
            }
        }
    }
}

@Composable
private fun HeaderAction(icon: Icon, label: String, onClick: () -> Unit) {
    Box(Modifier.size(44.dp).clickable(onClickLabel = label, onClick = onClick), contentAlignment = Alignment.Center) {
        ZIcon(icon, Design.colors.text, size = 18.dp)
    }
}

@Composable
private fun FileBodyView(file: FileView, path: String, finding: Boolean) {
    val colors = Design.colors
    val muted = colors.muted

    when (val body = file.body) {
        FileBody.Binary -> DiffNote("This file is not text, so it cannot be shown here.", muted)
        is FileBody.TooLarge -> DiffNote("This file is too large to show here (${sizeText(body.bytes)}).", muted)
        is FileBody.Text -> {
            if (body.cut) DiffNote("Showing the first ${body.lines.size} lines.", muted)
            if (hasCutLines(body.lines)) DiffNote("Very long lines are cut at $MAX_LINE_CHARS characters.", muted)
            val lines = remember(file) { capLines(body.lines) }
            val shown = remember(file, colors) { colouredLines(lines, path, colors) }
            var query by remember(file) { mutableStateOf("") }
            var active by remember(file) { mutableStateOf(0) }
            val matches = remember(file, query, finding) { if (finding) findMatches(lines, query) else emptyList() }
            val current = matches.getOrNull(active)

            if (finding) {
                FileFindBar(
                    query, matches.size, active,
                    onQuery = { query = it; active = 0 },
                    onNext = { active = nextMatch(active, matches.size) },
                    onPrevious = { active = previousMatch(active, matches.size) },
                )
            }

            FileLines(shown, current, current?.let { displayColumn(lines[it.line], it.start) } ?: 0)
        }
    }
}

/* one shared scroll state keeps every row aligned */
@Composable
private fun FileLines(lines: List<AnnotatedString>, current: FindMatch?, column: Int) {
    val scroll = rememberScrollState()
    val listState = rememberLazyListState()
    val measurer = rememberTextMeasurer()
    val density = LocalDensity.current
    val glyphPx = remember(density) { measurer.measure("0", styleOf(TextKind.MonoMeta, Color.Black)).size.width.toFloat() }
    val rowWidth = remember(lines, glyphPx, density) {
        with(density) { clampedRowPx(glyphPx, lines.maxOfOrNull { it.length } ?: 0, 24.dp.toPx()).toDp() }
    }

    val paddingPx = with(density) { 12.dp.toPx() }

    LaunchedEffect(current) {
        current?.let {
            listState.animateScrollToItem(it.line)
            scroll.animateScrollTo(matchScrollPx(glyphPx, column, paddingPx))
        }
    }

    LazyColumn(Modifier.fillMaxWidth(), state = listState) {
        itemsIndexed(lines) { index, line ->
            val mark = if (index == current?.line) Modifier.background(Design.colors.card) else Modifier

            Row(Modifier.fillMaxWidth().then(mark).horizontalScroll(scroll)) {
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

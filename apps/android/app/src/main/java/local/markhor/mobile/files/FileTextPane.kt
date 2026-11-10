package local.markhor.mobile.files

import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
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
import local.markhor.mobile.diff.tabsToSpaces
import local.markhor.mobile.servers.ChatRef

@Composable
fun FileTextPane(model: MarkhorModel, ref: ChatRef, path: String, onBack: () -> Unit) {
    val colors = Design.colors
    var load by remember(path) { mutableStateOf<Load<FileView>>(Load.Loading) }

    LaunchedEffect(path) {
        model.chatFile(ref, path)
            .onSuccess { load = Load.Ready(it) }
            .onFailure { load = Load.Failed(failureMessage(it)) }
    }

    Column(Modifier.fillMaxWidth().navigationBarsPadding()) {
        Row(
            Modifier.fillMaxWidth().clickable(onClick = onBack).padding(horizontal = 20.dp, vertical = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            ZIcon(Icon.ChevronLeft, colors.text, size = 18.dp)
            ZText(path, TextKind.MetaStrong, colors.text, Modifier.padding(start = 8.dp), maxLines = 2)
        }

        Hairline()

        when (val state = load) {
            Load.Loading -> DiffNote("Loading…", colors.muted)
            is Load.Failed -> DiffNote(state.message, colors.failed)
            is Load.Ready -> FileBodyView(state.value.body)
        }
    }
}

@Composable
private fun FileBodyView(body: FileBody) {
    val muted = Design.colors.muted

    when (body) {
        FileBody.Binary -> DiffNote("This file is not text, so it cannot be shown here.", muted)
        is FileBody.TooLarge -> DiffNote("This file is too large to show here (${sizeText(body.bytes)}).", muted)
        is FileBody.Text -> {
            if (body.cut) DiffNote("Showing the first ${body.lines.size} lines.", muted)
            FileLines(body.lines)
        }
    }
}

/* one shared scroll state keeps every row aligned */
@Composable
private fun FileLines(lines: List<String>) {
    val scroll = rememberScrollState()

    LazyColumn(Modifier.fillMaxWidth()) {
        itemsIndexed(lines) { _, line ->
            Row(Modifier.fillMaxWidth().horizontalScroll(scroll)) {
                BasicText(
                    tabsToSpaces(line).ifEmpty { " " },
                    Modifier.padding(horizontal = 12.dp),
                    style = styleOf(TextKind.MonoMeta, Design.colors.text),
                    softWrap = false,
                )
            }
        }
    }
}

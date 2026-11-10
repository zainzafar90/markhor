package local.markhor.mobile.files

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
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
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.ask.Load
import local.markhor.mobile.chat.failureMessage
import local.markhor.mobile.core.FileEntry
import local.markhor.mobile.core.FolderView
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.SheetHeader
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZSheet
import local.markhor.mobile.design.ZText
import local.markhor.mobile.diff.DiffNote
import local.markhor.mobile.diff.Hairline
import local.markhor.mobile.servers.ChatRef

/* fetches on open, tap and pull-to-refresh only */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun FilesSheet(model: MarkhorModel, ref: ChatRef, onClose: () -> Unit, openPath: String? = null) {
    val scope = rememberCoroutineScope()
    var load by remember { mutableStateOf<Load<FolderView>>(Load.Loading) }
    var folder by remember { mutableStateOf("") }
    var open by remember { mutableStateOf(openPath) }
    val generation = remember { LoadGeneration() }
    var refreshing by remember { mutableStateOf(false) }
    val reload: suspend () -> Unit = {
        val mine = generation.begin()

        model.chatFolder(ref, folder)
            .onSuccess { if (generation.isLatest(mine)) load = Load.Ready(it) }
            .onFailure { if (generation.isLatest(mine)) load = Load.Failed(failureMessage(it)) }

        /* the latest load clears the spinner */
        if (generation.isLatest(mine)) refreshing = false
    }

    LaunchedEffect(ref, folder) { reload() }

    ZSheet(onClose) {
        SheetHeader("Files", null, onClose)

        val path = open

        if (path != null) {
            FileTextPane(model, ref, path) { open = null }
        } else {
            PullToRefreshBox(
                isRefreshing = refreshing,
                onRefresh = { refreshing = true; scope.launch { reload() } },
                modifier = Modifier.fillMaxWidth().weight(1f, fill = false),
            ) {
                FolderBody(load, { folder = it }, { open = it })
            }
        }
    }
}

@Composable
private fun FolderBody(load: Load<FolderView>, onFolder: (String) -> Unit, onFile: (String) -> Unit) {
    when (load) {
        Load.Loading -> DiffNote("Loading…", Design.colors.muted)
        is Load.Failed -> DiffNote(load.message, Design.colors.failed)
        is Load.Ready -> FolderList(load.value, onFolder, onFile)
    }
}

@Composable
private fun FolderList(view: FolderView, onFolder: (String) -> Unit, onFile: (String) -> Unit) {
    val colors = Design.colors

    LazyColumn(Modifier.fillMaxWidth().navigationBarsPadding()) {
        item { DiffNote(view.folder.ifEmpty { "Workspace" }, colors.muted) }
        view.parent?.let { parent -> item { Hairline(); FileRow("..", true) { onFolder(parent) } } }
        if (view.truncated) item { DiffNote("The list is cut short.", colors.muted) }

        items(view.entries, key = { it.path }) { entry ->
            Hairline()
            FileRow(entry.name, entry.isFolder) { if (entry.isFolder) onFolder(entry.path) else onFile(entry.path) }
        }

        item { Hairline() }
    }
}

/* fixed height keeps rows from shifting */
@Composable
private fun FileRow(name: String, isFolder: Boolean, onClick: () -> Unit) {
    val colors = Design.colors

    Row(
        Modifier.fillMaxWidth().height(48.dp).clickable(onClick = onClick).padding(horizontal = 20.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        if (isFolder) ZIcon(Icon.Folder, colors.muted, size = 16.dp)
        ZText(name, TextKind.Body, colors.text, Modifier.weight(1f), maxLines = 1)
        if (isFolder) ZIcon(Icon.ChevronRight, colors.muted, size = 16.dp)
    }
}

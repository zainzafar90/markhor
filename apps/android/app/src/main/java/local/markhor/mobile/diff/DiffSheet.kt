package local.markhor.mobile.diff

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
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
import local.markhor.mobile.core.DiffFileView
import local.markhor.mobile.core.DiffView
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.SheetHeader
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZSheet
import local.markhor.mobile.design.ZText
import local.markhor.mobile.servers.ChatRef

/* fetches on open and on pull-to-refresh only */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun DiffSheet(model: MarkhorModel, ref: ChatRef, onClose: () -> Unit, opening: String? = null) {
    val scope = rememberCoroutineScope()
    var load by remember { mutableStateOf<Load<DiffView>>(Load.Loading) }
    var problem by remember { mutableStateOf<String?>(null) }
    var refreshing by remember { mutableStateOf(false) }
    var open by remember { mutableStateOf(opening) }
    val generation = remember { IntArray(1) }
    val reload: suspend () -> Boolean = {
        generation[0] += 1

        val mine = generation[0]

        model.chatDiff(ref)
            .onSuccess { if (mine == generation[0]) { load = Load.Ready(it); problem = null } }
            .onFailure { failure ->
                val message = failureMessage(failure)

                if (mine == generation[0]) {
                    if (load is Load.Ready) problem = message else load = Load.Failed(message)
                }
            }

        val latest = mine == generation[0]

        if (latest) refreshing = false

        latest
    }

    val git = remember(ref) { DiffGitState(model, ref, scope) { reload() } }

    val branch = remember(ref) {
        DiffBranchState(model, ref, scope, idle = { !git.busy }, lock = { git.lock(it) }) {
            reload()
        }
    }

    LaunchedEffect(ref) { reload() }

    ZSheet(onClose) {
        SheetHeader("Changes", null, onClose)

        PullToRefreshBox(
            isRefreshing = refreshing,
            onRefresh = { scope.launch { refreshing = true; reload() } },
            modifier = Modifier.fillMaxWidth().weight(1f, fill = false),
        ) {
            DiffBody(load, problem, open, { open = it }, gitBar = {
                DiffBranchPanel(branch, (load as? Load.Ready)?.value?.branch)
                DiffGitBar(git)
            })
        }
    }
}

@Composable
private fun DiffBody(
    load: Load<DiffView>, problem: String?, open: String?, onOpen: (String?) -> Unit, gitBar: @Composable () -> Unit,
) {
    val colors = Design.colors

    when (load) {
        Load.Loading -> DiffNote("Loading…", colors.muted)
        is Load.Failed -> DiffNote(load.message, colors.failed)
        is Load.Ready -> {
            val file = open?.let { path -> load.value.files.firstOrNull { it.path == path } }

            if (file != null) {
                DiffPatchPane(file, problem) { onOpen(null) }
            } else {
                DiffFileList(load.value, problem, onOpen, gitBar)
            }
        }
    }
}

@Composable
private fun DiffFileList(view: DiffView, problem: String?, onOpen: (String?) -> Unit, gitBar: @Composable () -> Unit) {
    val colors = Design.colors

    LazyColumn(Modifier.fillMaxWidth().navigationBarsPadding()) {
        item { DiffNote(diffSummary(view), colors.muted) }
        item { gitBar() }
        problem?.let { item { DiffNote(it, colors.failed) } }

        if (view.files.isEmpty()) {
            item { DiffNote("Nothing has changed yet.", colors.muted) }
        }

        items(view.files, key = { it.path }) { file ->
            Hairline()
            DiffFileRow(file) { onOpen(file.path) }
        }

        item { Hairline() }
    }
}

@Composable
private fun DiffFileRow(file: DiffFileView, onClick: () -> Unit) {
    val colors = Design.colors
    val detail = file.oldPath?.takeIf { file.state == local.markhor.mobile.core.DiffFileState.RENAMED }
        ?.let { "Renamed from $it" }
        ?: listOfNotNull(stateWord(file.state), folderOf(file.path)).joinToString(" · ")

    Row(
        Modifier.fillMaxWidth().clickable(onClick = onClick).padding(horizontal = 20.dp, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Column(Modifier.weight(1f)) {
            ZText(fileName(file.path), TextKind.Body, colors.text, maxLines = 1)
            ZText(detail, TextKind.Meta, colors.muted, maxLines = 1)
        }

        val added = file.additions
        val removed = file.deletions

        if (added != null && removed != null) {
            ZText("+$added", TextKind.MonoMeta, colors.done)
            ZText("−$removed", TextKind.MonoMeta, colors.failed)
        }

        ZIcon(Icon.ChevronRight, colors.muted, size = 16.dp)
    }
}

@Composable
internal fun Hairline() {
    Spacer(Modifier.fillMaxWidth().height(1.dp).background(Design.colors.line))
}

@Composable
internal fun DiffNote(text: String, color: androidx.compose.ui.graphics.Color) {
    ZText(text, TextKind.Meta, color, Modifier.padding(horizontal = 20.dp, vertical = 10.dp))
}

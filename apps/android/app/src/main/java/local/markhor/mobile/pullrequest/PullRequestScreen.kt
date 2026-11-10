package local.markhor.mobile.pullrequest

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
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
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import local.markhor.mobile.chat.ChatUriHandler
import local.markhor.mobile.core.PullRequestRow
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.IconTap
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

/* read-only; a tap opens the detail sheet */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun PullRequestScreen(feed: PullRequestFeed, projectName: String, onBack: () -> Unit) {
    val scope = rememberCoroutineScope()
    val context = LocalContext.current
    val links = ChatUriHandler(context) {}

    var selected by remember { mutableStateOf<PullRequestRow?>(null) }

    LaunchedEffect(feed) { feed.load() }

    selected?.let { row ->
        PullRequestDetailSheet(feed, row, onOpen = { links.openUri(row.url) }, onClose = { selected = null })
    }

    Column(Modifier.fillMaxWidth().navigationBarsPadding().padding(horizontal = 20.dp, vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            IconTap(Icon.ChevronLeft, "Back", onBack)
            Column {
                ZText("Pull requests", TextKind.Title, Design.colors.text, maxLines = 1)
                ZText(projectName, TextKind.Meta, Design.colors.muted, maxLines = 1)
            }
        }

        PullToRefreshBox(isRefreshing = feed.refreshing, onRefresh = { scope.launch { feed.load() } }, modifier = Modifier.fillMaxWidth()) {
            LazyColumn(Modifier.fillMaxWidth().defaultMinSize(minHeight = 240.dp)) {
                pullRequestBody(feed, scope) { selected = it }
            }
        }
    }
}

private fun LazyListScope.pullRequestBody(feed: PullRequestFeed, scope: CoroutineScope, open: (PullRequestRow) -> Unit) {
    val phase = feed.phase

    when (phase) {
        PullRequestPhase.Loading -> item { Note("Loading pull requests", Design.colors.muted) }
        is PullRequestPhase.Failed -> item { Note(phase.message, Design.colors.failed) }
        is PullRequestPhase.Loaded -> {
            if (phase.list.rows.isEmpty()) {
                item { Note("No open pull requests in ${phase.list.repo}.", Design.colors.muted) }
                return
            }

            item { Hairline() }
            items(phase.list.rows, key = { it.number.toString() }) { row ->
                PullRequestRowView(row) { open(row) }
                Hairline()
            }

            /* composes only once scrolled into view */
            if (phase.list.nextCursor != null) item { MoreFooter(feed, scope) }
        }
    }
}

@Composable
private fun MoreFooter(feed: PullRequestFeed, scope: CoroutineScope) {
    val failure = feed.moreFailure

    if (failure != null) {
        Box(Modifier.clickable(role = Role.Button) { scope.launch { feed.loadMore() } }) {
            Note("$failure Tap to try again.", Design.colors.failed)
        }
        return
    }

    LaunchedEffect(feed.phase, feed.refreshing) { feed.loadMore() }
    Note("Loading more", Design.colors.muted)
}

@Composable
private fun Note(text: String, color: androidx.compose.ui.graphics.Color) {
    ZText(text, TextKind.Body, color, Modifier.padding(vertical = 14.dp))
}

@Composable
private fun Hairline() {
    Spacer(Modifier.fillMaxWidth().height(1.dp).background(Design.colors.line))
}

@Composable
private fun PullRequestRowView(row: PullRequestRow, onClick: () -> Unit) {
    Column(
        Modifier.fillMaxWidth().defaultMinSize(minHeight = 52.dp).clickable(role = Role.Button, onClick = onClick).padding(vertical = 12.dp),
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        ZText(row.title, TextKind.BodyStrong, Design.colors.text, maxLines = 2)
        ZText(detailText(row), TextKind.Meta, Design.colors.muted, maxLines = 1)
    }
}

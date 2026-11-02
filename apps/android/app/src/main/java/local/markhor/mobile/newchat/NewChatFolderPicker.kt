package local.markhor.mobile.newchat

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import local.markhor.mobile.core.ProjectOption
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.IconTap
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZButton
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.flatPanel

/* browse one server's folders; home itself is not a project */
@Composable
fun NewChatFolderPicker(browser: FolderBrowser, onBack: () -> Unit, onUse: (ProjectOption) -> Unit) {
    val scope = rememberCoroutineScope()
    val page = browser.page

    LaunchedEffect(browser) { browser.load() }
    DisposableEffect(browser) { onDispose { browser.leave() } }

    Column(Modifier.fillMaxWidth().navigationBarsPadding().padding(horizontal = 20.dp, vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            IconTap(Icon.ChevronLeft, "Back", onBack)
            ZText(folderTitle(page?.path), TextKind.Title, Design.colors.text, maxLines = 1)
        }

        LazyColumn(Modifier.fillMaxWidth().heightIn(max = 360.dp).flatPanel()) {
            if (canGoUp(page?.path)) {
                item(key = "up") { FolderRow("Up one folder", false) { scope.launch { browser.goUp() } } }
            }

            items(page?.entries.orEmpty(), key = { "folder:${it.name}" }) { entry ->
                FolderRow(entry.name, entry.isGitRepo) { scope.launch { browser.enter(entry.name) } }
            }

            page?.nextCursor?.let { cursor ->
                /* a tap; each page rereads the folder */
                item(key = "more:$cursor") { MoreRow { scope.launch { browser.loadMore() } } }
            }
        }

        browser.error?.let { ZText(it, TextKind.Meta, Design.colors.failed) }

        ZButton(
            if (browser.opening) "Adding…" else "Use this folder",
            ButtonKind.Primary,
            { scope.launch { browser.open()?.let(onUse) } },
            Modifier.fillMaxWidth(),
            enabled = canUseFolder(page?.path, browser.opening, browser.loading),
        )
    }
}

@Composable
private fun MoreRow(onClick: () -> Unit) {
    Row(
        Modifier.fillMaxWidth().defaultMinSize(minHeight = 52.dp).clickable(role = Role.Button, onClick = onClick).padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        ZText("Show more", TextKind.BodyStrong, Design.colors.muted)
    }
}

@Composable
private fun FolderRow(name: String, isGit: Boolean, onClick: () -> Unit) {
    val colors = Design.colors

    Row(
        Modifier.fillMaxWidth().defaultMinSize(minHeight = 52.dp).clickable(role = Role.Button, onClick = onClick).padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        ZIcon(Icon.Folder, colors.muted, size = 18.dp)
        ZText(name, TextKind.BodyStrong, colors.text, Modifier.weight(1f), maxLines = 1)

        if (isGit) {
            ZText("Git", TextKind.Meta, colors.faint)
        }
    }
}

package local.markhor.mobile.newchat

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.ServerProjects
import local.markhor.mobile.deck.ProjectMark
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.flatPanel
import local.markhor.mobile.servers.groupHeader

/* offline servers have no rows */
@Composable
fun NewChatProjectPicker(state: NewChatState, onPick: (String, String?) -> Unit, onAddFolder: (String) -> Unit, onNewProject: (String) -> Unit, onPullRequests: (String, String, String) -> Unit) {
    Column(
        Modifier.fillMaxWidth().navigationBarsPadding().padding(horizontal = 20.dp, vertical = 8.dp).verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        state.groups.forEach { group ->
            groupHeader(group, state.several)?.let { ZText(it, TextKind.MetaStrong, Design.colors.muted, Modifier.padding(start = 4.dp, top = 4.dp)) }

            if (group.online) {
                GroupRows(state, group, onPick, onAddFolder, onNewProject, onPullRequests)
            }
        }
    }
}

@Composable
private fun GroupRows(state: NewChatState, group: ServerProjects, onPick: (String, String?) -> Unit, onAddFolder: (String) -> Unit, onNewProject: (String) -> Unit, onPullRequests: (String, String, String) -> Unit) {
    Column(Modifier.fillMaxWidth().flatPanel(), verticalArrangement = Arrangement.spacedBy(0.dp)) {
        PickerRow(state, group.serverId, null, "No project", "A scratch folder", onPick, onPullRequests)
        group.projects.forEach { PickerRow(state, group.serverId, it.id, it.name, it.pathLabel, onPick, onPullRequests) }
        AddFolderRow("Add a folder") { onAddFolder(group.serverId) }
        AddFolderRow("New project") { onNewProject(group.serverId) }
    }
}

@Composable
private fun PickerRow(state: NewChatState, serverId: String, id: String?, name: String, path: String, onPick: (String, String?) -> Unit, onPullRequests: (String, String, String) -> Unit) {
    val colors = Design.colors

    Row(
        Modifier.fillMaxWidth().defaultMinSize(minHeight = 52.dp).clickable(role = Role.Button) { onPick(serverId, id) }.padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        ProjectMark(id, name)
        ZText(name, TextKind.BodyStrong, colors.text, maxLines = 1)
        ZText(path, TextKind.MonoMeta, colors.faint, Modifier.weight(1f), maxLines = 1)

        if (state.server.serverId == serverId && state.projectId == id) {
            ZIcon(Icon.Check, colors.text, size = 18.dp)
        }

        if (id != null) {
            ZText(
                "PRs", TextKind.MetaStrong, colors.muted,
                Modifier.defaultMinSize(minHeight = 48.dp).clickable(onClickLabel = "Pull requests for $name", role = Role.Button) { onPullRequests(serverId, id, name) }.padding(horizontal = 6.dp).wrapContentHeight(Alignment.CenterVertically),
            )
        }
    }
}

@Composable
private fun AddFolderRow(title: String, onClick: () -> Unit) {
    val colors = Design.colors

    Row(
        Modifier.fillMaxWidth().defaultMinSize(minHeight = 52.dp).clickable(role = Role.Button, onClick = onClick).padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        ZIcon(Icon.Plus, colors.text, size = 16.dp)
        ZText(title, TextKind.BodyStrong, colors.text, maxLines = 1)
    }
}

package local.markhor.mobile.newchat

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.markhor.mobile.deck.ProjectMark
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.flatPanel

/* recent first, with a scratch option when the server allows it */
@Composable
fun NewChatProjectPicker(state: NewChatState) {
    Column(Modifier.fillMaxWidth().navigationBarsPadding().padding(horizontal = 20.dp, vertical = 8.dp).verticalScroll(rememberScrollState())) {
        Column(Modifier.fillMaxWidth().flatPanel(), verticalArrangement = Arrangement.spacedBy(0.dp)) {
            PickerRow(state, null, "No project", "A scratch folder")
            state.projects.forEach { PickerRow(state, it.id, it.name, it.pathLabel) }
        }

        if (state.projects.isEmpty()) {
            ZText("No projects yet. Add one on another device.", TextKind.Meta, Design.colors.muted, Modifier.padding(top = 12.dp))
        }
    }
}

@Composable
private fun PickerRow(state: NewChatState, id: String?, name: String, path: String) {
    val colors = Design.colors

    Row(
        Modifier.fillMaxWidth().defaultMinSize(minHeight = 52.dp).clickable(role = Role.Button) { state.choose(id) }.padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        ProjectMark(id, name)
        ZText(name, TextKind.BodyStrong, colors.text, maxLines = 1)
        ZText(path, TextKind.MonoMeta, colors.faint, Modifier.weight(1f), maxLines = 1)

        if (state.projectId == id) {
            ZIcon(Icon.Check, colors.text, size = 18.dp)
        }
    }
}

@Composable
fun NewChatProjectRow(state: NewChatState) {
    val colors = Design.colors
    val project = state.project

    Row(
        Modifier.fillMaxWidth().defaultMinSize(minHeight = 52.dp).flatPanel().clickable(role = Role.Button) { state.picking = true }.padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        ProjectMark(project?.id, project?.name ?: "No project")
        ZText(project?.name ?: "No project", TextKind.BodyStrong, colors.text, maxLines = 1)
        ZText(project?.pathLabel.orEmpty(), TextKind.MonoMeta, colors.faint, Modifier.weight(1f), maxLines = 1)
        ZIcon(Icon.ChevronRight, colors.muted, size = 16.dp)
    }
}

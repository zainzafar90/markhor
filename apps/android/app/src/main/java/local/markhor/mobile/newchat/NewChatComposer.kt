package local.markhor.mobile.newchat

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.markhor.mobile.composer.ActionKind
import local.markhor.mobile.composer.ComposerActionButton
import local.markhor.mobile.composer.ComposerAttachButton
import local.markhor.mobile.composer.Staged
import local.markhor.mobile.composer.StagedChips
import local.markhor.mobile.composer.UploadTarget
import local.markhor.mobile.deck.ProjectMark
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.flatPanel

/* iPhone layout: project and branch, then the panel */
@Composable
fun NewChatComposer(state: NewChatState, start: () -> Unit, uploads: UploadTarget, removeFile: (Staged) -> Unit) {
    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            NewChatProjectChip(state)
            NewChatBranchMenu(state.picks)
        }

        Column(Modifier.fillMaxWidth().flatPanel(Design.colors.ground, Design.colors.line, Design.radii.composer.dp).padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            if (state.files.staged.isNotEmpty()) {
                StagedChips(state.files.staged.toList(), removeFile)
            }

            NewChatField(state)

            Row(verticalAlignment = Alignment.CenterVertically) {
                ComposerAttachButton(uploads, state.agent != null)

                Row(Modifier.weight(1f), verticalAlignment = Alignment.CenterVertically) {
                    NewChatAgentPill(state, Modifier.weight(1f, fill = false))
                    NewChatModelMenu(state.picks, Modifier.weight(1f, fill = false))
                }

                ComposerActionButton(ActionKind.Send, state.canStart, start)
            }
        }
    }
}

@Composable
private fun NewChatProjectChip(state: NewChatState) {
    val colors = Design.colors
    val project = state.project

    Row(
        Modifier.defaultMinSize(minHeight = 44.dp).widthIn(max = 220.dp).clickable(role = Role.Button) { state.page = NewChatPage.Projects }.padding(horizontal = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        ProjectMark(project?.id, project?.name ?: "No project")
        ZText(state.chip, TextKind.BodyStrong, colors.text, Modifier.weight(1f, fill = false), maxLines = 1)
        ZIcon(Icon.ChevronDown, colors.muted, size = 12.dp)
    }
}

package local.markhor.mobile.newchat

import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.chat.groupModels
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText

@Composable
fun NewChatModelMenu(picks: NewChatPicks, modifier: Modifier = Modifier) {
    val colors = Design.colors

    if (offersModels(picks.models)) {
        val default = MenuRow("Default", picks.modelId == null, picks::pickDefaultModel)
        val groups = groupModels(picks.models).map { group ->
            MenuSection(group.title, group.models.map { MenuRow(it.label, isPickedModel(it, picks.modelId)) { picks.pick(it) } })
        }
        val sections = if (picks.offersDefaultModel) listOf(MenuSection(null, listOf(default))) + groups else groups

        ChoiceMenu("Model", sections, modifier) {
            ZText(picks.modelTitle, TextKind.MetaStrong, colors.text, Modifier.widthIn(max = 160.dp).weight(1f, fill = false), maxLines = 1)
        }
    } else if (picks.modelsUnavailable) {
        ZText("Models unavailable", TextKind.MetaStrong, colors.faint, maxLines = 1)
    }
}

@Composable
fun NewChatBranchMenu(picks: NewChatPicks) {
    val colors = Design.colors

    if (offersBranches(picks.branches)) {
        val rows = menuBranches(picks.branches?.branches.orEmpty()).map { MenuRow(it.name, picks.isPicked(it)) { picks.pick(it) } }

        ChoiceMenu("Branch", listOf(MenuSection("Others start a new worktree", rows))) {
            ZIcon(Icon.GitBranch, colors.text, size = 14.dp)
            ZText(picks.branchTitle, TextKind.MetaStrong, colors.text, Modifier.widthIn(max = 140.dp), maxLines = 1)
        }
    }
}

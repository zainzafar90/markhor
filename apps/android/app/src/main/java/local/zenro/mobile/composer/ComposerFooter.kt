package local.zenro.mobile.composer

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import local.zenro.mobile.chat.ChatActions
import local.zenro.mobile.core.ModelsView
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.zenro.mobile.chat.ChatModel
import local.zenro.mobile.chat.ChatSheet
import local.zenro.mobile.core.ChatSettingsView
import local.zenro.mobile.design.AgentMark
import local.zenro.mobile.design.agentLabel

/* model, effort, permission and plan; the agent is shown, not switched */
@Composable
fun ComposerFooter(chat: ChatModel, actions: ChatActions, onSheet: (ChatSheet) -> Unit) {
    val settings = chat.settings
    val models by produceState<ModelsView?>(null, settings.agent) { value = actions.models(settings.agent).getOrNull() }
    val tap = { sheet: ChatSheet -> if (settings.canChange) { { onSheet(sheet) } } else null }

    Row(
        Modifier.horizontalScroll(rememberScrollState()).padding(start = 12.dp, end = 12.dp, bottom = 10.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        AgentMark(settings.agent)
        ComposerChip(agentLabel(settings.agent), null)
        ComposerChip(modelLabel(settings.model, models), tap(ChatSheet.Model))

        ComposerChip(effortLabel(settings.effort), tap(ChatSheet.Effort))

        ComposerChip(permissionLabel(settings), tap(ChatSheet.Permission))
        ComposerChip(if (settings.plan) "Plan on" else "Plan off", tap(ChatSheet.Plan))
    }
}

fun permissionLabel(settings: ChatSettingsView): String =
    settings.permissionOptions.firstOrNull { it.kind == settings.permission }?.label ?: "Permissions"

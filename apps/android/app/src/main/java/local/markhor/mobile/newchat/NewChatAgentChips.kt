package local.markhor.mobile.newchat

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.design.AgentMark
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.agentLabel

/* a menu with several agents, a plain label with one */
@Composable
fun NewChatAgentPill(state: NewChatState) {
    val colors = Design.colors
    val current = state.agent

    when {
        current == null -> if (state.load is NewChatLoad.Ready) {
            ZText("Waiting for agents…", TextKind.MetaStrong, colors.muted, Modifier.defaultMinSize(minHeight = 44.dp).padding(top = 12.dp))
        }
        state.agents.size > 1 -> {
            val rows = state.agents.map { MenuRow(agentLabel(it.agent), it.agent == current) { state.agent = it.agent } }

            ChoiceMenu("Agent", listOf(MenuSection(null, rows))) { AgentLabel(current) }
        }
        else -> Row(Modifier.defaultMinSize(minHeight = 44.dp).padding(horizontal = 8.dp), verticalAlignment = Alignment.CenterVertically) { AgentLabel(current) }
    }
}

@Composable
private fun AgentLabel(agent: AgentKind) {
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        AgentMark(agent)
        ZText(agentLabel(agent), TextKind.MetaStrong, Design.colors.text, maxLines = 1)
    }
}

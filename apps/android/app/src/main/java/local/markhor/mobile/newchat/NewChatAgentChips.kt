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
fun NewChatAgentPill(state: NewChatState, modifier: Modifier = Modifier) {
    val colors = Design.colors
    val current = state.agent

    when {
        current == null -> if (state.load is NewChatLoad.Ready) {
            ZText("Waiting for agents…", TextKind.MetaStrong, colors.muted, Modifier.defaultMinSize(minHeight = 44.dp).padding(top = 12.dp))
        }
        state.agentChoices > 1 -> ChoiceMenu("Agent", listOf(MenuSection(null, agentRows(state))), modifier) { AgentLabel(current, state.agentTitle, Modifier.weight(1f, fill = false)) }
        else -> Row(modifier.defaultMinSize(minHeight = 44.dp).padding(horizontal = 8.dp), verticalAlignment = Alignment.CenterVertically) { AgentLabel(current, state.agentTitle) }
    }
}

private fun agentRows(state: NewChatState): List<MenuRow> {
    val native = state.agents.map { MenuRow(agentLabel(it.agent), state.agent == it.agent) { state.pickAgent(it.agent) } }
    val acp = state.acpAgents.map { MenuRow(it.label, state.acpAgent == it.id) { state.pickAcp(it.id) } }

    return native + acp
}

@Composable
private fun AgentLabel(agent: AgentKind, title: String, modifier: Modifier = Modifier) {
    Row(modifier, verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        AgentMark(agent)
        ZText(title, TextKind.MetaStrong, Design.colors.text, Modifier.weight(1f, fill = false), maxLines = 1)
    }
}

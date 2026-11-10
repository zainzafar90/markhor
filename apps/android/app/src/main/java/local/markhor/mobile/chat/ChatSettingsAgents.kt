package local.markhor.mobile.chat

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.design.AgentMark
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.agentLabel

const val WaitForTurn = "Wait for the turn to end, or Stop it"

data class TurnFacts(val offline: Boolean, val busy: Boolean)

/* an acp chat lists itself so it can leave */
fun agentChoices(agents: List<AgentKind>, current: AgentKind): List<AgentKind> =
    if (current == AgentKind.ACP && AgentKind.ACP !in agents) listOf(AgentKind.ACP) + agents else agents

fun showsAgents(agents: List<AgentKind>): Boolean = agents.size > 1

/* null: the agent may change */
fun agentBlockReason(facts: TurnFacts): String? = when {
    facts.offline -> "This server is offline."
    facts.busy -> WaitForTurn
    else -> null
}

/* "default" asks the server for the agent's own model */
fun switchModel(model: String): String? = model.takeUnless { it.isBlank() || it.equals("default", true) }

@Composable
fun ChatSettingsAgents(agents: List<AgentKind>, picked: AgentKind, blockReason: String?, onPick: (AgentKind) -> Unit) {
    val colors = Design.colors

    ZText("Agent", TextKind.MetaStrong, colors.muted, Modifier.padding(start = 4.dp, top = 8.dp))

    Group {
        agents.forEach { agent ->
            Row(
                Modifier.fillMaxWidth().defaultMinSize(minHeight = 52.dp).alpha(if (blockReason == null || agent == picked) 1f else 0.5f)
                    .clickable(enabled = blockReason == null, role = Role.RadioButton) { onPick(agent) }.padding(horizontal = 16.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                AgentMark(agent)
                ZText(agentLabel(agent), TextKind.Body, colors.text, maxLines = 1)
                Spacer(Modifier.weight(1f))

                if (agent == picked) {
                    ZIcon(Icon.Check, colors.text)
                }
            }
        }
    }

    blockReason?.let { ZText(it, TextKind.Meta, colors.muted, Modifier.padding(start = 4.dp)) }
}

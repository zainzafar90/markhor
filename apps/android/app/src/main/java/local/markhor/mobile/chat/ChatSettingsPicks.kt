package local.markhor.mobile.chat

import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.client
import local.markhor.mobile.core.AcpAgentOption
import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.core.ChatSettingsView
import local.markhor.mobile.core.ModelsView
import local.markhor.mobile.design.agentLabel

/* acp is the agent id of an ACP pick */
class AgentPick(val agent: AgentKind, val acp: String? = null, val label: String = agentLabel(agent)) {
    /* the label never decides which agent it is */
    override fun equals(other: Any?) = other is AgentPick && other.agent == agent && other.acp == acp

    override fun hashCode() = 31 * agent.hashCode() + (acp?.hashCode() ?: 0)
}

fun currentPick(view: ChatSettingsView) = AgentPick(view.agent, view.acpAgent)

/* built-in agents first, then the installed ACP ones */
fun pickRows(agents: List<AgentKind>, acp: List<AcpAgentOption>, view: ChatSettingsView): List<AgentPick> {
    val builtIn = agentChoices(agents.filter { it != AgentKind.ACP }, view.agent)
        .filter { it != AgentKind.ACP || view.acpAgent == null }
        .map { AgentPick(it) }
    val own = view.acpAgent?.takeIf { id -> acp.none { it.id == id } }?.let { AgentPick(AgentKind.ACP, it, it) }
    val installed = acp.map { AgentPick(AgentKind.ACP, it.id, it.label) }

    return listOfNotNull(own) + builtIn + installed
}

suspend fun loadPickModels(model: MarkhorModel, serverId: String, actions: ChatActions, pick: AgentPick): Result<ModelsView> {
    val id = pick.acp ?: return actions.models(pick.agent)
    val client = model.client(serverId) ?: return Result.failure(IllegalStateException("This server is offline."))

    return runCatching { client.newChatAcpModels(id) }
}

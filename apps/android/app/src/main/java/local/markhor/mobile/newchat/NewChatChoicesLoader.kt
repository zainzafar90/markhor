package local.markhor.mobile.newchat

import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.core.AgentKind

/* a failed list only leaves its menu out */
suspend fun followModels(model: MarkhorModel, state: NewChatState) {
    val agent = state.agent ?: return state.picks.resetModels(emptyList(), state.modelsScope)
    val server = state.server
    val picks = state.picks

    val acp = state.acpAgent.takeIf { agent == AgentKind.ACP }

    val saved = if (acp == null) model.savedModels(server, agent).getOrDefault(emptyList()) else emptyList()

    picks.resetModels(saved, state.modelsScope)

    val found = acp?.let { model.acpModels(server, it) } ?: model.chatModels(server, agent, state.projectId)

    found.fold(picks::modelsFound) { picks.modelsFailed() }
}

suspend fun followBranches(model: MarkhorModel, state: NewChatState) {
    state.picks.resetBranches(state.branchesScope)

    val project = state.projectId ?: return

    model.chatBranches(state.server, project).onSuccess(state.picks::branchesFound)
}

package local.markhor.mobile.newchat

import local.markhor.mobile.app.MarkhorModel

/* a failed list only leaves its menu out */
suspend fun followModels(model: MarkhorModel, state: NewChatState) {
    val agent = state.agent ?: return state.picks.resetModels(emptyList())
    val server = state.server
    val picks = state.picks

    picks.resetModels(model.savedModels(server, agent).getOrDefault(emptyList()))
    model.chatModels(server, agent, state.projectId).fold(picks::modelsFound) { picks.modelsFailed() }
}

suspend fun followBranches(model: MarkhorModel, state: NewChatState) {
    state.picks.resetBranches()

    val project = state.projectId ?: return

    model.chatBranches(state.server, project).onSuccess(state.picks::branchesFound)
}

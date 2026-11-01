package local.markhor.mobile.newchat

import local.markhor.mobile.app.bind
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.servers.firstOnline

/* agents come from the server the chat will start on */
suspend fun switchServer(model: MarkhorModel, state: NewChatState, serverId: String): Result<Unit> {
    if (serverId == state.server.serverId) {
        return Result.success(Unit)
    }

    val binding = model.bind(serverId)

    return model.agents(binding).map { state.selectServer(binding, it) }
}

suspend fun loadNewChat(model: MarkhorModel, state: NewChatState, resumed: StartInput?) {
    val groups = model.projects().getOrElse { return state.failed(it) }
    val first = firstOnline(groups) ?: return state.failed("No server answered. Try again in a moment.")
    val binding = model.bind(first.serverId)
    val agents = model.agents(binding).getOrElse { return state.failed(it) }

    state.loaded(groups, binding, agents)

    if (resumed != null) {
        switchServer(model, state, resumed.serverId).onSuccess { state.restore(resumed) }
    }
}

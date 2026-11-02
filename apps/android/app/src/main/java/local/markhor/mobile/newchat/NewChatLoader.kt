package local.markhor.mobile.newchat

import androidx.compose.runtime.snapshotFlow
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.first
import local.markhor.mobile.app.bind
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.servers.firstOnline

private const val AGENT_RETRY_MS = 1_000L

/* agents come from the server the chat will start on */
suspend fun switchServer(model: MarkhorModel, state: NewChatState, serverId: String): Result<Unit> {
    if (serverId == state.server.serverId && state.agents.isNotEmpty()) {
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

/* agents arrive with the first sync */
suspend fun awaitAgents(model: MarkhorModel, state: NewChatState) {
    while (state.agents.isEmpty()) {
        delay(AGENT_RETRY_MS)
        state.offerAgents(model.agents(state.server).getOrElse { return })
    }
}

/* failed text stays with its server */
suspend fun restoreStart(model: MarkhorModel, state: NewChatState, input: StartInput) {
    snapshotFlow { state.load }.first { it !is NewChatLoad.Loading }
    switchServer(model, state, input.serverId).fold(
        onSuccess = { state.restore(input) },
        onFailure = { state.text = input.text },
    )
}

package local.markhor.mobile.pullrequest

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.call
import local.markhor.mobile.core.PullRequestList
import local.markhor.mobile.deck.failureText
import local.markhor.mobile.servers.ServerBinding

sealed interface PullRequestPhase {
    data object Loading : PullRequestPhase
    data class Loaded(val list: PullRequestList) : PullRequestPhase
    data class Failed(val message: String) : PullRequestPhase
}

/* one read on open and one per pull-down; stale replies are dropped */
class PullRequestFeed(private val model: MarkhorModel, private val server: ServerBinding, private val projectId: String) {
    var phase by mutableStateOf<PullRequestPhase>(PullRequestPhase.Loading)
        private set
    var refreshing by mutableStateOf(false)
        private set

    private var generation = 0

    suspend fun load() {
        generation += 1

        val mine = generation

        refreshing = true
        model.call("pull requests", server) { it.pullRequests(projectId, server.ticket) }.fold(
            onSuccess = { if (mine == generation) phase = PullRequestPhase.Loaded(it) },
            onFailure = { if (mine == generation) phase = PullRequestPhase.Failed(failureText(it)) },
        )

        if (mine == generation) {
            refreshing = false
        }
    }
}

package local.markhor.mobile.pullrequest

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.call
import local.markhor.mobile.core.PullRequestDetail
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
    var moreFailure by mutableStateOf<String?>(null)
        private set

    private var loadingMore = false

    private var generation = 0

    suspend fun load() {
        generation += 1

        val mine = generation

        loadingMore = false
        refreshing = true
        model.call("pull requests", server) { it.pullRequests(projectId, null, server.ticket) }.fold(
            onSuccess = {
                if (mine == generation) {
                    moreFailure = null
                    phase = PullRequestPhase.Loaded(it)
                }
            },
            onFailure = { if (mine == generation) phase = PullRequestPhase.Failed(failureText(it)) },
        )

        if (mine == generation) {
            refreshing = false
        }
    }

    /* called when the end shows; one page per call, no timer */
    suspend fun loadMore() {
        val loaded = phase as? PullRequestPhase.Loaded ?: return
        val cursor = loaded.list.nextCursor ?: return

        if (!canLoadMore(refreshing, loadingMore)) return

        loadingMore = true

        val mine = generation

        try {
            model.call("pull requests more", server) { it.pullRequests(projectId, cursor, server.ticket) }.fold(
                onSuccess = {
                    if (mine == generation) {
                        moreFailure = null
                        phase = PullRequestPhase.Loaded(PullRequestList(loaded.list.repo, mergePages(loaded.list.rows, it.rows), it.nextCursor))
                    }
                },
                onFailure = { if (mine == generation) moreFailure = failureText(it) },
            )
        } finally {
            /* a newer generation owns the flag */
            if (mine == generation) loadingMore = false
        }
    }

    /* one read when the sheet opens */
    suspend fun detail(number: ULong): Result<PullRequestDetail> =
        model.call("pull request detail", server) { it.pullRequestDetail(projectId, number, server.ticket) }

    suspend fun comment(number: ULong, head: String, text: String): Result<Unit> =
        model.call("pull request comment", server) { it.pullRequestComment(projectId, number, head, text, server.ticket) }

    suspend fun approve(number: ULong, head: String): Result<Unit> =
        model.call("pull request approve", server) { it.pullRequestApprove(projectId, number, head, server.ticket) }
}

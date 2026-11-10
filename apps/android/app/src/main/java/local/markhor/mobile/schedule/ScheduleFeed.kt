package local.markhor.mobile.schedule

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.call
import local.markhor.mobile.core.ScheduleRow
import local.markhor.mobile.deck.failureText
import local.markhor.mobile.servers.ServerBinding

sealed interface SchedulePhase {
    data object Loading : SchedulePhase
    data class Loaded(val rows: List<ScheduleRow>) : SchedulePhase
    data class Failed(val message: String) : SchedulePhase
}

/* one read on open and one per pull-down; stale replies are dropped */
class ScheduleFeed(private val model: MarkhorModel, private val server: ServerBinding) {
    var phase by mutableStateOf<SchedulePhase>(SchedulePhase.Loading)
        private set
    var refreshing by mutableStateOf(false)
        private set

    private var generation = 0

    suspend fun load() {
        generation += 1

        val mine = generation

        refreshing = true
        model.call("schedules", server) { it.schedules(server.ticket) }.fold(
            onSuccess = { if (mine == generation) phase = SchedulePhase.Loaded(it) },
            onFailure = { if (mine == generation) phase = SchedulePhase.Failed(failureText(it)) },
        )

        if (mine == generation) {
            refreshing = false
        }
    }
}

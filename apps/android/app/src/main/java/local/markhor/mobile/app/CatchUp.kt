package local.markhor.mobile.app

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import local.markhor.mobile.core.AwayStop
import local.markhor.mobile.servers.ChatRef
import local.markhor.mobile.servers.ref

/* stops freeze when Catch up starts */
data class AwayWalk(val stops: List<AwayStop>, val index: Int = 0) {
    val current: AwayStop? get() = stops.getOrNull(index)
    val position: String get() = "${minOf(index + 1, stops.size)} of ${stops.size}"
    val isLast: Boolean get() = index >= stops.size - 1

    fun advance(): AwayWalk = copy(index = index + 1)

    /* the walk goes on from the same place */
    fun without(serverId: String): AwayWalk? {
        val kept = stops.filter { it.serverId != serverId }
        val before = stops.take(index).count { it.serverId != serverId }

        return if (before >= kept.size) null else AwayWalk(kept, before)
    }
}

/* S11: stops open via the deep-link target */
class CatchUp(private val target: MutableStateFlow<ChatRef?>, private val dismiss: () -> Unit) {
    private val walkState = MutableStateFlow<AwayWalk?>(null)
    val walk: StateFlow<AwayWalk?> = walkState.asStateFlow()

    fun start(stops: List<AwayStop>) {
        val first = AwayWalk(stops)

        first.current?.let {
            walkState.value = first
            target.value = it.ref()
        }
    }

    fun next() {
        val held = walkState.value ?: return

        if (held.isLast) {
            finish()
            return
        }

        val moved = held.advance()

        walkState.value = moved
        target.value = moved.current?.ref()
    }

    fun forget(serverId: String) {
        val held = walkState.value ?: return
        val next = held.without(serverId)

        walkState.value = next

        if (held.current?.serverId == serverId) {
            next?.current?.let { target.value = it.ref() }
        }
    }

    /* pairing changed: old walk's chats are stale */
    fun reset() {
        walkState.value = null
    }

    fun finish() {
        walkState.value = null
        dismiss()
    }
}

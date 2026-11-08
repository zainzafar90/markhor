package local.markhor.mobile.app

import android.content.Context
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import local.markhor.mobile.core.MarkhorFleet
import local.markhor.mobile.core.ServerSummary
import local.markhor.mobile.servers.ChatRef
import local.markhor.mobile.servers.ServerDiff
import local.markhor.mobile.servers.ServerView
import local.markhor.mobile.servers.diffServers
import local.markhor.mobile.servers.noticeTarget
import local.markhor.mobile.servers.unpairedNotice

private const val NOTICE_MS = 8_000L

/* tracks which servers exist and what was lost */
class ServerWatch(private val context: Context) {
    private val scope = MainScope()
    private val listState = MutableStateFlow<List<ServerSummary>>(emptyList())
    private val noticeState = MutableStateFlow<String?>(null)
    @Volatile private var view = ServerView.Empty

    val list: StateFlow<List<ServerSummary>> = listState.asStateFlow()
    val notice: StateFlow<String?> = noticeState.asStateFlow()

    /* set while the user removes a server */
    var removing = false

    fun reset(fleet: MarkhorFleet) {
        view = viewOf(fleet)
        listState.value = view.servers
    }

    fun hasAny(): Boolean = view.servers.isNotEmpty()

    fun firstId(): String = view.servers.firstOrNull()?.id ?: "primary"

    fun noticeTarget(link: String, fleet: MarkhorFleet): ChatRef? =
        noticeTarget(link, fleet::serverForPairing, view.servers.firstOrNull()?.id)

    /* reads the vault; keep off main */
    fun read(fleet: MarkhorFleet): ServerView = viewOf(fleet)

    fun note(next: ServerView): ServerDiff {
        val diff = diffServers(view, next)

        view = next
        listState.value = next.servers
        dropNotices(diff, next)

        if (!removing && next.servers.isNotEmpty()) {
            diff.gone.firstOrNull()?.let { show(unpairedNotice(it.name)) }
        }

        return diff
    }

    fun show(text: String) {
        noticeState.value = text
        scope.launch {
            delay(NOTICE_MS)

            if (noticeState.value == text) {
                noticeState.value = null
            }
        }
    }

    /* other servers' notices stay */
    private fun dropNotices(diff: ServerDiff, next: ServerView) {
        if (diff.lostPairings.isEmpty()) {
            return
        }

        if (next.servers.isEmpty()) {
            clearAttention(context)
            cancelAttentionChecks(context)
        } else {
            clearAttention(context, diff.lostPairings)
        }
    }

    private fun viewOf(fleet: MarkhorFleet): ServerView {
        val servers = fleet.servers()

        return ServerView(
            servers = servers,
            pairings = knownPairings(servers.map { fleet.client(it.id)?.pairingId() }) ?: view.pairings,
            tickets = servers.mapNotNull { server -> fleet.pairingTicket(server.id)?.let { server.id to it } }.toMap(),
        )
    }
}

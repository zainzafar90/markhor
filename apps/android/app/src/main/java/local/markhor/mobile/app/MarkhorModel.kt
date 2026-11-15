/* Derived from Zeron (MIT, © 2026 Wing) */
package local.markhor.mobile.app

import android.app.Application
import android.os.Handler
import android.os.Looper
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import local.markhor.mobile.core.ChangeScope
import local.markhor.mobile.core.ClientListener
import local.markhor.mobile.core.ConnectionState
import local.markhor.mobile.core.CoreException
import local.markhor.mobile.core.InboxSnapshot
import local.markhor.mobile.core.MarkhorFleet
import local.markhor.mobile.core.ServerSummary
import local.markhor.mobile.core.UsageIsland
import local.markhor.mobile.pair.PairVaults
import local.markhor.mobile.servers.ChatRef
import local.markhor.mobile.servers.ServerView
import local.markhor.mobile.servers.movedNotice

class MarkhorModel(internal val app: Application) : ClientListener {
    private val main = Handler(Looper.getMainLooper())
    internal val scope = MainScope()
    private var fleet: MarkhorFleet? = null
    private val connectionNotice = ConnectionNotice()
    private val servers = ServerWatch(app)

    val settings = MarkhorSettings(app)
    val chatTarget = MutableStateFlow<ChatRef?>(null)
    val newChatRequests = local.markhor.mobile.newchat.NewChatRequests()
    val inboxRequests = InboxRequests()
    val liveComposers = local.markhor.mobile.composer.LiveComposers<local.markhor.mobile.composer.ComposerModel>()
    val newChatStarter = local.markhor.mobile.newchat.NewChatStarter(scope) { chatTarget.value = it }
    val catchUp = CatchUp(chatTarget) { fleet?.dismissAway() }
    var launch: Launch = Launch.Live
        private set

    private val inboxState = MutableStateFlow(emptyInbox())
    private val usageState = MutableStateFlow<UsageIsland?>(null)
    private val noticeState = MutableStateFlow<String?>(null)
    private val linkState = MutableStateFlow<String?>(null)
    private val startState = MutableStateFlow<String?>(null)
    private val claimState = MutableStateFlow(false)
    private val lostState = MutableSharedFlow<String>(extraBufferCapacity = 8)

    val inbox: StateFlow<InboxSnapshot> = inboxState.asStateFlow()
    val usage: StateFlow<UsageIsland?> = usageState.asStateFlow()
    val notice: StateFlow<String?> = noticeState.asStateFlow()
    val pendingLink: StateFlow<String?> = linkState.asStateFlow()
    val startError: StateFlow<String?> = startState.asStateFlow()
    val claiming: StateFlow<Boolean> = claimState.asStateFlow()
    val deckNotice: StateFlow<String?> = servers.notice
    val serverList: StateFlow<List<ServerSummary>> = servers.list

    /* lost or re-paired server closes its chat */
    val serverLost: SharedFlow<String> = lostState.asSharedFlow()

    /* one fleet per process; demo replaces it */
    fun start(options: Launch) {
        if (fleet != null && launch.demo == options.demo && launch.servers == options.servers) {
            return
        }

        fleet?.close()
        fleet = null
        launch = options

        try {
            val opened = if (options.demo) MarkhorFleet.demo(this, options.servers) else MarkhorFleet(clientConfig(app), PairVaults(app), this)
            opened.pruneEmptySlots()
            opened.setShelfRule(settings.shelf.value.rule())

            fleet = opened
            servers.reset(opened)
        } catch (error: CoreException) {
            logFailure("start", error)
            startState.value = userText(error)
        }
    }

    /* saved on the phone, applied by the core */
    fun setShelf(next: ShelfPrefs) {
        settings.updateShelf(next)
        fleet?.setShelfRule(next.rule())
    }

    fun resume() {
        fleet?.resume()
        connectionNotice.sawPairing(servers.hasAny())
        pullAll()
        scope.launch { refresh() }
    }

    fun suspend() {
        fleet?.suspend()
    }

    fun networkChanged() {
        fleet?.networkChanged()
    }

    fun noteInput() {
        fleet?.noteInput()
    }

    internal val core: MarkhorFleet? get() = fleet

    /* listener runs on core thread; hop to main */
    override fun onChange(scope: ChangeScope) {
        val seen = if (scope == ChangeScope.CONNECTION) fleet?.let(servers::read) else null
        main.post { pull(scope, seen) }
    }

    fun openLink(link: String?) {
        if (link != null) {
            linkState.value = link
        }
    }

    /* deep link handed over once, never kept */
    fun takeLink(): String? = linkState.value.also { linkState.value = null }

    fun hasServers(): Boolean = servers.hasAny()

    fun firstServerId(): String = servers.firstId()

    fun chatLinkTarget(link: String): ChatRef? = fleet?.let { servers.noticeTarget(link, it) }

    fun previewPair(link: String) = fleet?.pairPreview(link)

    suspend fun claimPair(link: String, host: String): Result<Unit> {
        claimState.value = true

        try {
            return fleetCall("pair") { it.pairClaim(link) }.map { outcome ->
                noticeState.value = null
                pullAll()
                outcome.replaced?.let { servers.show(movedNotice(it, host)) }
            }
        } finally {
            claimState.value = false
        }
    }

    suspend fun refresh(): Result<Unit> = fleetCall("refresh") { it.refresh() }

    /* last server gone shows the pair screen */
    fun unpair(serverId: String): Result<Unit> {
        val held = fleet ?: return Result.failure(IllegalStateException("not started"))

        connectionNotice.leftByChoice()
        servers.removing = true

        return try {
            held.remove(serverId)
            pull(ChangeScope.CONNECTION)
            Result.success(Unit)
        } catch (error: CoreException) {
            logFailure("unpair", error)
            Result.failure(error)
        } finally {
            servers.removing = false
        }
    }

    private fun pullAll() {
        ChangeScope.entries.forEach { pull(it) }
    }

    internal fun pull(scope: ChangeScope, seen: ServerView? = null) {
        val held = fleet ?: return

        if (scope == ChangeScope.CONNECTION) {
            servers.note(seen ?: servers.read(held)).voided.forEach { lostState.tryEmit(it); catchUp.forget(it) }
            noteConnection(held.connectionState())
        }

        /* usage rides along with inbox-only refreshes */
        inboxState.value = held.inboxSnapshot()
        usageState.value = held.usageIsland()
    }

    private fun noteConnection(next: ConnectionState) {
        when (connectionNotice.note(next, servers.hasAny())) {
            NoticeChange.SHOW -> noticeState.value = userText(CoreException.Unpaired())
            NoticeChange.CLEAR -> noticeState.value = null
            NoticeChange.KEEP -> Unit
        }
    }
}

/* Derived from Zeron (MIT, © 2026 Wing) */
package local.markhor.mobile.app

import android.app.Application
import android.os.Handler
import android.os.Looper
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import local.markhor.mobile.core.AnswerInput
import local.markhor.mobile.core.ApprovalDetail
import local.markhor.mobile.core.ChangeScope
import local.markhor.mobile.core.ChatHandle
import local.markhor.mobile.core.ClientListener
import local.markhor.mobile.core.ConnectionState
import local.markhor.mobile.core.CoreException
import local.markhor.mobile.core.InboxSnapshot
import local.markhor.mobile.core.QuestionDetail
import local.markhor.mobile.core.UsageIsland
import local.markhor.mobile.core.MarkhorClient
import local.markhor.mobile.pair.PairVault

/* owns the Rust client; republishes its snapshots as flows on main */
class MarkhorModel(internal val app: Application) : ClientListener {
    private val main = Handler(Looper.getMainLooper())
    private val scope = MainScope()
    private var client: MarkhorClient? = null
    private val connectionNotice = ConnectionNotice()
    private var lastPairing: String? = null

    val settings = MarkhorSettings(app)
    val chatTarget = MutableStateFlow<String?>(null)

    val liveComposers = local.markhor.mobile.composer.LiveComposers<local.markhor.mobile.composer.ComposerModel>()
    val newChatStarter = local.markhor.mobile.newchat.NewChatStarter(scope) { chatTarget.value = it }
    val catchUp = CatchUp(chatTarget) { client?.dismissAway() }
    var launch: Launch = Launch.Live
        private set

    private val inboxState = MutableStateFlow(emptyInbox())
    private val usageState = MutableStateFlow<UsageIsland?>(null)
    private val noticeState = MutableStateFlow<String?>(null)
    private val linkState = MutableStateFlow<String?>(null)
    private val startState = MutableStateFlow<String?>(null)

    val inbox: StateFlow<InboxSnapshot> = inboxState.asStateFlow()
    val usage: StateFlow<UsageIsland?> = usageState.asStateFlow()
    val notice: StateFlow<String?> = noticeState.asStateFlow()
    val pendingLink: StateFlow<String?> = linkState.asStateFlow()
    val startError: StateFlow<String?> = startState.asStateFlow()

    /* one client per process; only a changed demo flag replaces it */
    fun start(options: Launch) {
        if (client != null && launch.demo == options.demo) {
            return
        }

        client?.run { releaseListener(); close() }
        client = null
        launch = options

        try {
            client = if (options.demo) MarkhorClient.demo(this) else MarkhorClient(clientConfig(app), PairVault(app), this)
            lastPairing = client?.pairingId()
        } catch (error: CoreException) {
            logFailure("start", error)
            startState.value = userText(error)
        }
    }

    fun resume() {
        client?.resume()
        connectionNotice.sawPairing(client?.pairedHost() != null)
        pullAll()
        scope.launch { refresh() }
    }

    fun suspend() {
        client?.suspend()
    }

    internal val core: MarkhorClient? get() = client

    /* listener thread is the core's, so hop to main before reading */
    override fun onChange(scope: ChangeScope) {
        main.post { pull(scope) }
    }

    fun openLink(link: String?) {
        if (link != null) {
            linkState.value = link
        }
    }

    /* a deep link is handed over once and never kept */
    fun takeLink(): String? = linkState.value.also { linkState.value = null }

    fun pairedHost(): String? = client?.pairedHost()

    fun openChat(id: String): Result<ChatHandle> = runCatching { client?.openChat(id) ?: error("not started") }
        .onFailure { (it as? CoreException)?.let { e -> logFailure("open chat", e) } }

    fun previewPair(link: String) = client?.pairPreview(link)

    suspend fun claimPair(link: String): Result<Unit> = call("pair") { it.pairClaim(link) }

    suspend fun refresh(): Result<Unit> = call("refresh") { it.refresh() }

    suspend fun approvalDetail(chatId: String): Result<ApprovalDetail> =
        demoApprovalGate(launch)
            ?: call("approval detail") { it.approvalDetail(chatId) }.map { demoStretch(launch, it) }

    suspend fun decideApproval(approvalId: String, allow: Boolean) =
        call("decide approval") { it.decideApproval(approvalId, allow) }

    suspend fun questionDetail(chatId: String): Result<QuestionDetail> =
        demoQuestionGate(launch) ?: call("question detail") { it.questionDetail(chatId) }

    suspend fun answerQuestion(questionId: String, answers: List<AnswerInput>) =
        call("answer question") { it.answerQuestion(questionId, answers) }

    suspend fun skipQuestion(questionId: String) = call("skip question") { it.skipQuestion(questionId) }

    suspend fun shelve(chatId: String) = call("shelve") { it.shelve(chatId) }

    suspend fun unshelve(chatId: String) = call("unshelve") { it.unshelve(chatId) }

    suspend fun stopRun(chatId: String) = call("stop run") { it.stopRun(chatId) }

    suspend fun markSeen(chatId: String) = call("mark seen") { it.markSeen(chatId) }

    fun unpair(): Result<Unit> {
        val held = client ?: return Result.failure(IllegalStateException("not started"))

        connectionNotice.leftByChoice()

        return try {
            held.unpair()
            Result.success(Unit)
        } catch (error: CoreException) {
            logFailure("unpair", error)
            Result.failure(error)
        }
    }

    internal suspend fun <T> call(step: String, work: suspend (MarkhorClient) -> T): Result<T> {
        val held = client ?: return Result.failure(IllegalStateException("not started"))

        return try {
            Result.success(work(held))
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (error: CoreException) {
            logFailure(step, error)
            Result.failure(error)
        }
    }

    private fun pullAll() {
        ChangeScope.entries.forEach { pull(it) }
    }

    private fun pull(scope: ChangeScope) {
        val held = client ?: return

        if (scope == ChangeScope.CONNECTION) {
            noteConnection(held.connectionState())
            notePairing(held)
        }

        /* usage rides along with refreshes that only announce the inbox */
        inboxState.value = held.inboxSnapshot()
        usageState.value = held.usageIsland()
    }

    /* a new or ended pairing leaves nothing of the old one on screen */
    private fun notePairing(held: MarkhorClient) {
        val current = held.pairingId()

        if (current == lastPairing) {
            return
        }

        lastPairing = current
        clearAttention(app)
        catchUp.reset()
        cancelAttentionChecks(app)
    }

    private fun noteConnection(next: ConnectionState) {
        when (connectionNotice.note(next, client?.pairedHost() != null)) {
            NoticeChange.SHOW -> noticeState.value = userText(CoreException.Unpaired())
            NoticeChange.CLEAR -> noticeState.value = null
            NoticeChange.KEEP -> Unit
        }
    }
}

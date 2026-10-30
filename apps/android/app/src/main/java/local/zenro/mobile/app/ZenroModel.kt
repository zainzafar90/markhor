/* Derived from Zeron (MIT, © 2026 Wing) */
package local.zenro.mobile.app

import android.app.Application
import android.os.Handler
import android.os.Looper
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import local.zenro.mobile.core.AnswerInput
import local.zenro.mobile.core.ApprovalDetail
import local.zenro.mobile.core.ChangeScope
import local.zenro.mobile.core.ChatHandle
import local.zenro.mobile.core.ClientListener
import local.zenro.mobile.core.ConnectionState
import local.zenro.mobile.core.CoreException
import local.zenro.mobile.core.InboxSnapshot
import local.zenro.mobile.core.QuestionDetail
import local.zenro.mobile.core.UsageIsland
import local.zenro.mobile.core.ZenroClient
import local.zenro.mobile.pair.PairVault

/* owns the Rust client; republishes its snapshots as flows on main */
class ZenroModel(private val app: Application) : ClientListener {
    private val main = Handler(Looper.getMainLooper())
    private val scope = MainScope()
    private var client: ZenroClient? = null
    private var unpairedByUser = false
    private var lastConnection = ConnectionState.CONNECTING
    private var hadPairing = false
    private var lastPairing: String? = null

    val settings = ZenroSettings(app)
    val chatTarget = MutableStateFlow<String?>(null)
    val newChatStarter = local.zenro.mobile.newchat.NewChatStarter(scope) { chatTarget.value = it }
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
            client = if (options.demo) ZenroClient.demo(this) else ZenroClient(clientConfig(app), PairVault(app), this)
            lastPairing = client?.pairingId()
        } catch (error: CoreException) {
            logFailure("start", error)
            startState.value = userText(error)
        }
    }

    fun resume() {
        client?.resume()
        hadPairing = hadPairing || client?.pairedHost() != null
        pullAll()
        scope.launch { refresh() }
    }

    fun suspend() {
        client?.suspend()
    }

    /* any touch in the foreground; 30 quiet minutes open an away */
    fun noteInput() {
        client?.noteInput()
    }

    fun pairingId(): String? = client?.pairingId()

    /* demo only: the check the background worker would run */
    suspend fun attentionCheck() = call("check") { it.backgroundCheck() }

    suspend fun tell(alerts: List<local.zenro.mobile.core.AttentionAlert>) {
        client?.let { tellAttention(app, it, alerts) }
    }

    /* demo only: pretend a long break */
    fun demoAway(minutes: UInt) {
        client?.demoAway(minutes)
    }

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

        unpairedByUser = true

        return try {
            held.unpair()
            Result.success(Unit)
        } catch (error: CoreException) {
            logFailure("unpair", error)
            Result.failure(error)
        }
    }

    internal suspend fun <T> call(step: String, work: suspend (ZenroClient) -> T): Result<T> {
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
    private fun notePairing(held: ZenroClient) {
        val current = held.pairingId()

        if (current == lastPairing) {
            return
        }

        lastPairing = current
        clearAttention(app)
        catchUp.reset()
        cancelAttentionChecks(app)
    }

    /* a 401 returns to pair; leaving by choice shows no notice */
    private fun noteConnection(next: ConnectionState) {
        val previous = lastConnection

        lastConnection = next

        if (showUnpairedNotice(next, hadPairing || previous.isPaired(), unpairedByUser)) {
            noticeState.value = userText(CoreException.Unpaired())
        }

        if (next == ConnectionState.UNPAIRED) {
            hadPairing = false
        } else {
            noticeState.value = null
            unpairedByUser = false
            hadPairing = hadPairing || previous.isPaired() || client?.pairedHost() != null
        }
    }
}

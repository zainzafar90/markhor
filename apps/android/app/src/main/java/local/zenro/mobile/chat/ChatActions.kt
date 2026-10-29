package local.zenro.mobile.chat

import kotlinx.coroutines.CancellationException
import local.zenro.mobile.app.logFailure
import local.zenro.mobile.app.userText
import local.zenro.mobile.core.AgentKind
import local.zenro.mobile.core.ChatHandle
import local.zenro.mobile.core.ChatSettingsView
import local.zenro.mobile.core.CoreException
import local.zenro.mobile.core.ModelsView
import local.zenro.mobile.core.SendMode
import local.zenro.mobile.core.SendResolution
import local.zenro.mobile.core.SendReceipt
import local.zenro.mobile.core.SettingsChange
import local.zenro.mobile.core.ToolDetail

/* every core call returns a Result so screens show a message, never crash */
class ChatActions(private val handle: ChatHandle) {
    suspend fun loadOlder(): Result<Unit> = guard("load older") { handle.loadOlder() }

    suspend fun toolDetail(key: String): Result<ToolDetail> = guard("tool detail") { handle.toolDetail(key) }

    suspend fun send(text: String, ids: List<String>, mode: SendMode, runId: String?): Result<SendReceipt> =
        guard("send") { handle.send(text, ids, mode, runId) }

    suspend fun resolve(commandId: String, action: SendResolution): Result<Unit> =
        guard("resolve send") { handle.resolveSend(commandId, action) }

    suspend fun sendNow(commandId: String, runId: String?): Result<Unit> =
        guard("send now") { handle.sendQueuedNow(commandId, runId) }

    suspend fun stop(runId: String): Result<Unit> = guard("stop") { handle.stop(runId) }

    suspend fun models(agent: AgentKind): Result<ModelsView> = guard("models") { handle.models(agent) }

    suspend fun apply(change: SettingsChange): Result<ChatSettingsView> = guard("apply settings") { handle.applySettings(change) }

    suspend fun upload(path: String, name: String, mime: String): Result<String> =
        guard("upload") { handle.uploadAttachmentFile(path, name, mime) }

    suspend fun removeAttachment(id: String): Result<Unit> = guard("remove attachment") { handle.removeAttachment(id) }

    fun saveDraft(text: String): Result<Unit> = runCatchingCore("save draft") { handle.setDraft(text) }

    private suspend fun <T> guard(step: String, work: suspend () -> T): Result<T> = try {
        Result.success(work())
    } catch (cancelled: CancellationException) {
        throw cancelled
    } catch (error: CoreException) {
        logFailure(step, error)
        Result.failure(error)
    }

    private fun <T> runCatchingCore(step: String, work: () -> T): Result<T> = try {
        Result.success(work())
    } catch (error: CoreException) {
        logFailure(step, error)
        Result.failure(error)
    }
}

fun failureMessage(error: Throwable): String = (error as? CoreException)?.let(::userText) ?: "Something went wrong."

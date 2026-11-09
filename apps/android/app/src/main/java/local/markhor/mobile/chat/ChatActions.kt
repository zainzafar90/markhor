package local.markhor.mobile.chat

import androidx.compose.ui.graphics.ImageBitmap
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import local.markhor.mobile.app.logFailure
import local.markhor.mobile.app.userText
import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.core.AttachmentView
import local.markhor.mobile.core.ChatHandle
import local.markhor.mobile.core.ChatSettingsView
import local.markhor.mobile.core.CoreException
import local.markhor.mobile.core.ModelsView
import local.markhor.mobile.core.SendMode
import local.markhor.mobile.core.SendResolution
import local.markhor.mobile.core.SendReceipt
import local.markhor.mobile.core.SettingsChange
import local.markhor.mobile.core.SwitchedAgent
import local.markhor.mobile.core.ToolDetail
import java.io.File
import java.io.IOException

private const val THUMBNAIL_BUDGET = 8L * 1024 * 1024

/* core calls return Result; screens never crash */
class ChatActions(private val handle: ChatHandle) {
    private val thumbnails = BoundedCache<ImageBitmap>(THUMBNAIL_BUDGET) { it.width.toLong() * it.height * 4 }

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

    suspend fun switchAgent(agent: AgentKind, model: String?): Result<SwitchedAgent> =
        guard("switch agent") { handle.switchAgent(agent, model) }

    suspend fun upload(path: String, name: String, mime: String): Result<String> =
        guard("upload") { handle.uploadAttachmentFile(path, name, mime) }

    suspend fun thumbnail(id: String): ImageBitmap? {
        thumbnails.get(id)?.let { return it }

        return guard("thumbnail") { handle.attachmentBytes(id, true) }
            .map { bytes -> withContext(Dispatchers.Default) { decodeThumbnail(bytes) } }
            .getOrNull()
            ?.also { thumbnails.put(id, it) }
    }

    /* the temp file is gone before this returns */
    suspend fun fullImage(id: String, dir: File): Result<ImageBitmap> {
        val file = withContext(Dispatchers.IO) { createViewFile(dir) }
            .getOrElse { return Result.failure(it) }

        try {
            return guard("save attachment") { handle.attachmentToFile(id, file.path) }
                .mapCatching { withContext(Dispatchers.IO) { decodeFullImage(file) } ?: throw IOException("not an image") }
        } finally {
            file.delete()
        }
    }

    suspend fun removeAttachment(id: String): Result<Unit> = guard("remove attachment") { handle.removeAttachment(id) }

    /* a refused send's files, staged again in core */
    fun heldFiles(commandId: String): Result<List<AttachmentView>> =
        runCatchingCore("held files") { handle.heldFiles(commandId) }

    fun saveDraft(text: String): Result<Unit> = runCatchingCore("save draft") { handle.setDraft(text) }

    /* returns only once the draft is on disk */
    fun saveDraftNow(text: String): Result<Unit> = runCatchingCore("save draft now") { handle.saveDraftNow(text) }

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

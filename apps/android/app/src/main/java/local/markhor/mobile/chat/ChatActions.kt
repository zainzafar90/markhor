package local.markhor.mobile.chat

import androidx.compose.ui.graphics.ImageBitmap
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import local.markhor.mobile.app.logFailure
import local.markhor.mobile.app.userText
import local.markhor.mobile.composer.THUMBNAIL_EDGE
import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.core.AttachmentView
import local.markhor.mobile.core.ChatHandle
import local.markhor.mobile.core.GalleryItem
import local.markhor.mobile.core.GallerySource
import local.markhor.mobile.core.galleryAttachmentKey
import local.markhor.mobile.core.galleryProjectKey
import local.markhor.mobile.core.newAttachmentId
import local.markhor.mobile.core.ComposerTrigger
import local.markhor.mobile.core.Suggestions
import local.markhor.mobile.core.ChatSettingsView
import local.markhor.mobile.core.CoreException
import local.markhor.mobile.core.ModelsView
import local.markhor.mobile.core.OptionsChange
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
class ChatActions(private val handle: ChatHandle, private val cacheDir: File) {
    private val thumbnails = BoundedCache<ImageBitmap>(THUMBNAIL_BUDGET) { it.width.toLong() * it.height * 4 }

    suspend fun loadOlder(): Result<Unit> = guard("load older") { handle.loadOlder() }

    suspend fun toolDetail(key: String): Result<ToolDetail> = guard("tool detail") { handle.toolDetail(key) }

    suspend fun send(text: String, ids: List<String>, mode: SendMode, runId: String?): Result<SendReceipt> =
        guard("send") { handle.send(text, ids, mode, runId) }

    suspend fun resolve(commandId: String, action: SendResolution): Result<Unit> =
        guard("resolve send") { handle.resolveSend(commandId, action) }

    suspend fun sendNow(commandId: String, runId: String?): Result<Unit> =
        guard("send now") { handle.sendQueuedNow(commandId, runId) }

    suspend fun suggestions(found: ComposerTrigger): Result<Suggestions> =
        guard("suggestions") { handle.suggestions(found) }

    suspend fun editQueued(commandId: String, text: String): Result<Unit> =
        guard("edit queued") { handle.editQueued(commandId, text) }

    suspend fun stop(runId: String): Result<Unit> = guard("stop") { handle.stop(runId) }

    suspend fun models(agent: AgentKind): Result<ModelsView> = guard("models") { handle.models(agent) }

    suspend fun apply(change: SettingsChange): Result<ChatSettingsView> = guard("apply settings") { handle.applySettings(change) }

    suspend fun applyOptions(change: OptionsChange): Result<ChatSettingsView> =
        guard("apply agent options") { handle.applyAgentOptions(change) }

    suspend fun switchAgent(agent: AgentKind, acpAgent: String?, model: String?): Result<SwitchedAgent> =
        guard("switch agent") { handle.switchAgent(agent, acpAgent, model) }

    /* the id is ours, so the sent row can show local bytes at once */
    suspend fun upload(path: String, name: String, mime: String, thumbnail: ByteArray?): Result<String> {
        val id = newAttachmentId()

        thumbnail?.let { bytes -> withContext(Dispatchers.Default) { decodeThumbnail(bytes) }?.let { thumbnails.put(id, it) } }

        return guard("upload") { handle.uploadAttachmentFile(path, name, mime, thumbnail, id) }
    }

    /* gallery lists only pictures already loaded */
    fun loadedGalleryKeys(): List<String> = thumbnails.keys().map { if (it.startsWith("path:")) it else galleryAttachmentKey(it) }

    suspend fun projectThumbnail(path: String): ImageBitmap? {
        val key = galleryProjectKey(path)

        thumbnails.get(key)?.let { return it }

        return guard("project thumbnail") { handle.projectImageBytes(path) }
            .getOrNull()
            ?.let { bytes -> withContext(Dispatchers.Default) { decodeBytes(bytes, TILE_EDGE_PX) } }
            ?.also { thumbnails.put(key, it) }
    }

    suspend fun sendClosingReply(blockId: String, index: Int): Result<Unit> =
        guard("closing reply") { handle.sendClosingReply(blockId, index.toUInt()) }.map { }

    suspend fun galleryImage(item: GalleryItem): Result<ImageBitmap> = when (val source = item.source) {
        is GallerySource.Attachment -> fullImage(source.id, cacheDir)
        is GallerySource.Project -> guard("project image") { handle.projectImageBytes(source.path) }
            .mapCatching { bytes -> withContext(Dispatchers.Default) { decodeBytes(bytes, FULL_IMAGE_EDGE) } ?: throw IOException("not an image") }
    }

    suspend fun thumbnail(id: String): ImageBitmap? {
        thumbnails.get(id)?.let { return it }

        val sent = guard("thumbnail") { handle.attachmentBytes(id, true) }
        val image = when {
            sent.isSuccess -> withContext(Dispatchers.Default) { decodeThumbnail(sent.getOrThrow()) }
            sent.exceptionOrNull().isMissingThumbnail() -> image(id, cacheDir, THUMBNAIL_EDGE).getOrNull()
            else -> null
        }

        return image?.also { thumbnails.put(id, it) }
    }

    suspend fun fullImage(id: String, dir: File): Result<ImageBitmap> = image(id, dir, FULL_IMAGE_EDGE)

    /* the temp file is gone before this returns */
    private suspend fun image(id: String, dir: File, edge: Int): Result<ImageBitmap> {
        val file = withContext(Dispatchers.IO) { createViewFile(dir) }
            .getOrElse { return Result.failure(it) }

        try {
            return guard("save attachment") { handle.attachmentToFile(id, file.path) }
                .mapCatching { withContext(Dispatchers.IO) { decodeFullImage(file, edge) } ?: throw IOException("not an image") }
        } finally {
            file.delete()
        }
    }

    suspend fun removeAttachment(id: String): Result<Unit> = guard("remove attachment") { handle.removeAttachment(id) }

    /* a refused send's files, staged again in core */
    fun heldFiles(commandId: String, text: String): Result<List<AttachmentView>> =
        runCatchingCore("held files") { handle.heldFiles(commandId, text) }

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

/* images uploaded before thumbnails existed have none */
private fun Throwable?.isMissingThumbnail(): Boolean =
    this is CoreException.Rejected && status == 404.toUShort()

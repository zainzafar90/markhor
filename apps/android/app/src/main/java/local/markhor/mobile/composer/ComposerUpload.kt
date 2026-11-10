package local.markhor.mobile.composer

import android.content.Context
import android.net.Uri
import android.provider.OpenableColumns
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import local.markhor.mobile.chat.ChatActions
import java.io.File
import java.io.IOException

private var counter = 0L

fun nextLocalId(): Long = ++counter

typealias Upload = suspend (path: String, name: String, mime: String, thumbnail: ByteArray?) -> Result<String>

/* where picked files are listed and sent: a chat, or a new chat */
class UploadTarget(
    val stage: (Staged) -> Unit,
    val finish: (Long, Result<String>) -> Unit,
    val upload: Upload,
    /* set when uploads outlive the form */
    val scope: CoroutineScope? = null,
    /* runs at pick time; freezes what the upload needs */
    val bind: (() -> Upload)? = null,
)

fun uploadScope(target: UploadTarget, local: CoroutineScope): CoroutineScope = target.scope ?: local

fun uploadTarget(model: ComposerModel, actions: ChatActions) = UploadTarget(model::stage, model::finish, actions::upload)

/* copied to cache, uploaded, then deleted */
fun uploadUri(context: Context, uri: Uri, target: UploadTarget, scope: CoroutineScope) {
    val resolver = context.contentResolver
    val picked = displayName(context, uri)
    val pickedMime = resolver.getType(uri) ?: "application/octet-stream"
    val item = Staged(nextLocalId(), picked, null)

    val send = target.bind?.invoke() ?: target.upload

    target.stage(item)
    uploadScope(target, scope).launch {
        val result = withContext(Dispatchers.IO) {
            copyToCache(context, uri).mapCatching { file -> withThumbnail(shrunk(context, file, picked, pickedMime)) }
        }
            .fold(
                { ready -> send(ready.file.path, ready.name, ready.mime, ready.thumbnail).also { ready.file.delete() } },
                { Result.failure(it) },
            )

        target.finish(item.localId, result)
    }
}

private class Ready(val file: File, val name: String, val mime: String, val thumbnail: ByteArray? = null)

/* images carry a small preview for the chat row */
private fun withThumbnail(ready: Ready): Ready =
    if (ready.mime.startsWith("image/")) Ready(ready.file, ready.name, ready.mime, thumbnailJpeg(ready.file)) else ready

/* over 5 MiB becomes a smaller jpeg */
private fun shrunk(context: Context, file: File, name: String, mime: String): Ready {
    if (!needsShrink(mime, file.length())) {
        return Ready(file, name, mime)
    }

    val small = File.createTempFile(TEMP_PREFIX, TEMP_SUFFIX, context.cacheDir)
    val outcome = shrinkImage(file, small)

    file.delete()
    outcome.onFailure { small.delete() }

    return Ready(outcome.getOrThrow(), name.substringBeforeLast('.', name) + ".jpg", "image/jpeg")
}

private const val TEMP_PREFIX = "upload"
private const val TEMP_SUFFIX = ".bin"

/* a kill mid-upload leaves its copy behind */
fun sweepUploadTemps(dir: File) {
    dir.listFiles { file -> file.name.startsWith(TEMP_PREFIX) && file.name.endsWith(TEMP_SUFFIX) }
        ?.forEach { it.delete() }
}

private fun copyToCache(context: Context, uri: Uri): Result<File> = try {
    val file = File.createTempFile(TEMP_PREFIX, TEMP_SUFFIX, context.cacheDir)
    val input = context.contentResolver.openInputStream(uri) ?: throw IOException("unreadable")

    input.use { source -> file.outputStream().use { source.copyTo(it) } }
    Result.success(file)
} catch (error: IOException) {
    Result.failure(error)
} catch (error: SecurityException) {
    Result.failure(error)
}

private fun displayName(context: Context, uri: Uri): String {
    val cursor = context.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)

    return cursor?.use { if (it.moveToFirst()) it.getString(0) else null } ?: "attachment"
}

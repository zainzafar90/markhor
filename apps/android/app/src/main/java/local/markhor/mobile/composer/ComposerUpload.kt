package local.markhor.mobile.composer

import android.content.Context
import android.net.Uri
import android.provider.OpenableColumns
import android.util.Log
import android.graphics.BitmapFactory
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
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
    /* set when uploads outlive the picker row */
    val scope: CoroutineScope? = null,
    /* runs at pick time; freezes what the upload needs */
    val bind: (() -> Upload)? = null,
    val preview: (Long, ImageBitmap) -> Unit = { _, _ -> },
)

fun uploadScope(target: UploadTarget, local: CoroutineScope): CoroutineScope = target.scope ?: local

fun uploadTarget(model: ComposerModel, actions: ChatActions) = UploadTarget(model::stage, model::finish, actions::upload, scope = model.appScope, preview = model::preview)

/* copied to cache, uploaded, then deleted */
fun uploadUri(context: Context, uri: Uri, target: UploadTarget, scope: CoroutineScope) {
    val send = target.bind?.invoke() ?: target.upload

    uploadScope(target, scope).launch {
        val info = withContext(Dispatchers.IO) { pickedInfo(context, uri) }
        val item = Staged(nextLocalId(), info.getOrNull()?.name ?: "attachment", null)

        target.stage(item)

        val result = info.fold(
            { picked -> withContext(Dispatchers.IO) { prepared(context, uri, picked) }.fold(
                { ready -> showPreview(target, item.localId, ready.thumbnail); send(ready.file.path, ready.name, ready.mime, ready.thumbnail).also { ready.file.delete() } },
                { Result.failure(it) },
            ) },
            { Result.failure(it) },
        )

        target.finish(item.localId, result)
    }
}

private fun prepared(context: Context, uri: Uri, picked: Picked): Result<Ready> =
    copyToCache(context, uri).mapCatching { file ->
        try {
            withThumbnail(shrunk(context, file, picked.name, picked.mime))
        } catch (error: Exception) {
            file.delete()
            throw error
        }
    }

private fun showPreview(target: UploadTarget, localId: Long, jpeg: ByteArray?) {
    val image = jpeg?.let { BitmapFactory.decodeByteArray(it, 0, it.size) } ?: return

    target.preview(localId, image.asImageBitmap())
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
    val input = context.contentResolver.openInputStream(uri)

    if (input == null) {
        file.delete()
        Result.failure(IOException("unreadable"))
    } else {
        copyBounded(input, file)
    }
} catch (error: IOException) {
    Result.failure(error)
} catch (error: SecurityException) {
    Result.failure(error)
}

private class Picked(val name: String, val mime: String)

/* provider errors become an attachment failure */
private fun pickedInfo(context: Context, uri: Uri): Result<Picked> = try {
    val resolver = context.contentResolver
    val name = resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)
        ?.use { if (it.moveToFirst()) it.getString(0) else null } ?: "attachment"

    Result.success(Picked(name, resolver.getType(uri) ?: "application/octet-stream"))
} catch (error: SecurityException) {
    Log.w("ComposerUpload", "provider refused ${uri.scheme}://${uri.authority}", error)
    Result.failure(error)
} catch (error: RuntimeException) {
    Log.w("ComposerUpload", "provider failed ${uri.scheme}://${uri.authority}", error)
    Result.failure(error)
}

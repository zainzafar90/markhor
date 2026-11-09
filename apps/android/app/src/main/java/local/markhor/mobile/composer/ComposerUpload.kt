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

/* copied to cache, uploaded, then deleted */
fun uploadUri(context: Context, uri: Uri, model: ComposerModel, actions: ChatActions, scope: CoroutineScope) {
    val resolver = context.contentResolver
    val picked = displayName(context, uri)
    val pickedMime = resolver.getType(uri) ?: "application/octet-stream"
    val item = Staged(nextLocalId(), picked, null, isImage = isImageMime(pickedMime))

    model.stage(item)
    scope.launch {
        val result = withContext(Dispatchers.IO) {
            copyToCache(context, uri).mapCatching { file -> withThumbnail(shrunk(context, file, picked, pickedMime)) }
        }
            .fold(
                { ready -> actions.upload(ready.file.path, ready.name, ready.mime, ready.thumbnail).also { ready.file.delete() } },
                { Result.failure(it) },
            )

        model.finish(item.localId, result)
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

private const val VIEW_TEMP_MAX_AGE_MS = 60L * 60 * 1000

/* a kill mid-upload or mid-view leaves its copy behind */
fun sweepUploadTemps(dir: File, now: Long = System.currentTimeMillis()) {
    dir.listFiles { file -> isUploadTemp(file) || isStaleViewTemp(file, now) }?.forEach { it.delete() }
}

private fun isUploadTemp(file: File) = file.name.startsWith(TEMP_PREFIX) && file.name.endsWith(TEMP_SUFFIX)

private fun isStaleViewTemp(file: File, now: Long) =
    file.name.startsWith("view") && file.name.endsWith(".img") && now - file.lastModified() > VIEW_TEMP_MAX_AGE_MS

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

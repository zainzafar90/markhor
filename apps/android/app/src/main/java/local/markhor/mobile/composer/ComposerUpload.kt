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

/* copied to cache, uploaded, then deleted */
fun uploadUri(context: Context, uri: Uri, model: ComposerModel, actions: ChatActions, scope: CoroutineScope) {
    val resolver = context.contentResolver
    val name = displayName(context, uri)
    val mime = resolver.getType(uri) ?: "application/octet-stream"
    val item = Staged(++counter, name, null)

    model.stage(item)
    scope.launch {
        val result = withContext(Dispatchers.IO) { copyToCache(context, uri) }
            .fold({ file -> actions.upload(file.path, name, mime).also { file.delete() } }, { Result.failure(it) })

        model.finish(item.localId, result)
    }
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

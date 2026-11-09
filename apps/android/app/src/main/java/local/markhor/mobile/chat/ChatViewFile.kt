package local.markhor.mobile.chat

import java.io.File
import java.io.IOException

fun createViewFile(dir: File): Result<File> = try {
    Result.success(File.createTempFile("view", ".img", dir))
} catch (error: IOException) {
    Result.failure(error)
}

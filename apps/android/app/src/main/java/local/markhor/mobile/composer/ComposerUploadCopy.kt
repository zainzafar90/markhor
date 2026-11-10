package local.markhor.mobile.composer

import java.io.File
import java.io.IOException
import java.io.InputStream

/* matches the server's upload budget */
const val UPLOAD_MAX_BYTES = 512L * 1024 * 1024

/* fails once over the limit; never leaves the file behind */
fun copyBounded(source: InputStream, into: File, limit: Long = UPLOAD_MAX_BYTES): Result<File> = try {
    source.use { input ->
        into.outputStream().use { output ->
            val buffer = ByteArray(COPY_BUFFER)
            var total = 0L

            while (true) {
                val read = input.read(buffer)

                if (read < 0) break

                total += read
                if (total > limit) throw IOException("file is too large to upload")

                output.write(buffer, 0, read)
            }
        }
    }
    Result.success(into)
} catch (error: IOException) {
    into.delete()
    Result.failure(error)
} catch (error: SecurityException) {
    into.delete()
    Result.failure(error)
}

private const val COPY_BUFFER = 64 * 1024

package local.markhor.mobile.composer

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Matrix
import android.media.ExifInterface
import java.io.File
import java.io.IOException
import kotlin.math.max
import kotlin.math.roundToInt

/* Claude refuses inline images over 5 MiB */
const val SHRINK_OVER_BYTES = 5L * 1024 * 1024
const val SHRINK_MAX_EDGE = 2000
/* ported from T3 Code (MIT): apps/web/src/lib/imageCompression.ts */
private val QUALITY_STEPS = intArrayOf(92, 85, 78, 68)
private val SCALE_STEPS = floatArrayOf(1f, 0.75f, 0.55f)

/* gifs stay as they are */
fun needsShrink(mime: String, bytes: Long): Boolean =
    mime.startsWith("image/") && mime != "image/gif" && bytes > SHRINK_OVER_BYTES

fun fitEdge(width: Int, height: Int, maxEdge: Int, scale: Float): Pair<Int, Int> {
    val longest = max(width, height)
    val ratio = (if (longest > maxEdge) maxEdge.toFloat() / longest else 1f) * scale

    return max(1, (width * ratio).roundToInt()) to max(1, (height * ratio).roundToInt())
}

data class ExifTurn(val degrees: Int, val mirror: Boolean)

/* rotate first, then mirror across the vertical axis */
fun exifTurn(orientation: Int): ExifTurn = when (orientation) {
    ExifInterface.ORIENTATION_FLIP_HORIZONTAL -> ExifTurn(0, true)
    ExifInterface.ORIENTATION_ROTATE_180 -> ExifTurn(180, false)
    ExifInterface.ORIENTATION_FLIP_VERTICAL -> ExifTurn(180, true)
    ExifInterface.ORIENTATION_TRANSPOSE -> ExifTurn(90, true)
    ExifInterface.ORIENTATION_ROTATE_90 -> ExifTurn(90, false)
    ExifInterface.ORIENTATION_TRANSVERSE -> ExifTurn(270, true)
    ExifInterface.ORIENTATION_ROTATE_270 -> ExifTurn(270, false)
    else -> ExifTurn(0, false)
}

internal fun upright(decoded: Bitmap, source: File): Bitmap {
    val orientation = try {
        ExifInterface(source.path).getAttributeInt(ExifInterface.TAG_ORIENTATION, ExifInterface.ORIENTATION_NORMAL)
    } catch (_: IOException) {
        ExifInterface.ORIENTATION_NORMAL
    }
    val turn = exifTurn(orientation)

    if (turn == ExifTurn(0, false)) {
        return decoded
    }

    val matrix = Matrix().apply {
        postRotate(turn.degrees.toFloat())

        if (turn.mirror) {
            postScale(-1f, 1f)
        }
    }
    val turned = Bitmap.createBitmap(decoded, 0, 0, decoded.width, decoded.height, matrix, true)

    if (turned !== decoded) {
        decoded.recycle()
    }

    return turned
}

private fun sampleSize(width: Int, height: Int): Int {
    var sample = 1

    while (max(width, height) / (sample * 2) >= SHRINK_MAX_EDGE) {
        sample *= 2
    }

    return sample
}

/* returns a new jpeg of at most 5 MiB or fails */
fun shrinkImage(source: File, into: File): Result<File> {
    val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }

    BitmapFactory.decodeFile(source.path, bounds)

    if (bounds.outWidth <= 0 || bounds.outHeight <= 0) {
        return Result.failure(IOException("that image could not be read"))
    }

    val sampled = BitmapFactory.decodeFile(
        source.path,
        BitmapFactory.Options().apply { inSampleSize = sampleSize(bounds.outWidth, bounds.outHeight) },
    ) ?: return Result.failure(IOException("that image could not be read"))
    val decoded = upright(sampled, source)

    try {
        for (scale in SCALE_STEPS) {
            val (width, height) = fitEdge(decoded.width, decoded.height, SHRINK_MAX_EDGE, scale)
            val sized = Bitmap.createScaledBitmap(decoded, width, height, true)

            try {
                for (quality in QUALITY_STEPS) {
                    into.outputStream().use { sized.compress(Bitmap.CompressFormat.JPEG, quality, it) }

                    if (into.length() <= SHRINK_OVER_BYTES) {
                        return Result.success(into)
                    }
                }
            } finally {
                if (sized !== decoded) {
                    sized.recycle()
                }
            }
        }
    } finally {
        decoded.recycle()
    }

    return Result.failure(IOException("that image is too large to shrink"))
}

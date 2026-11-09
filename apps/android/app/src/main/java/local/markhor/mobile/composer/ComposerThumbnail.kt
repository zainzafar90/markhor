package local.markhor.mobile.composer

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import local.markhor.mobile.chat.sampleSizeFor
import java.io.ByteArrayOutputStream
import java.io.File

/* server refuses thumbnails over 30 KiB */
const val THUMBNAIL_MAX_BYTES = 30 * 1024
const val THUMBNAIL_EDGE = 320
private val THUMBNAIL_QUALITY = intArrayOf(80, 65, 50, 35)

/* a small bounded jpeg, or null when unreadable */
fun thumbnailJpeg(source: File): ByteArray? {
    val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }

    BitmapFactory.decodeFile(source.path, bounds)

    if (bounds.outWidth <= 0 || bounds.outHeight <= 0) {
        return null
    }

    val options = BitmapFactory.Options().apply {
        inSampleSize = sampleSizeFor(bounds.outWidth, bounds.outHeight, THUMBNAIL_EDGE)
    }
    val sampled = BitmapFactory.decodeFile(source.path, options) ?: return null
    val decoded = upright(sampled, source)
    val (width, height) = fitEdge(decoded.width, decoded.height, THUMBNAIL_EDGE, 1f)
    val sized = Bitmap.createScaledBitmap(decoded, width, height, true)

    try {
        return THUMBNAIL_QUALITY.asSequence()
            .map { quality -> ByteArrayOutputStream().also { sized.compress(Bitmap.CompressFormat.JPEG, quality, it) }.toByteArray() }
            .firstOrNull { it.size <= THUMBNAIL_MAX_BYTES }
    } finally {
        if (sized !== decoded) {
            sized.recycle()
        }

        decoded.recycle()
    }
}

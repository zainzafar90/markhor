package local.markhor.mobile.chat

import android.graphics.BitmapFactory
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import local.markhor.mobile.composer.upright
import java.io.File
import kotlin.math.max

/* bounds memory for a full-size photo */
const val FULL_IMAGE_EDGE = 2400

/* a power of two keeping the longest edge at or over edge */
fun sampleSizeFor(width: Int, height: Int, edge: Int): Int {
    var sample = 1

    while (max(width, height) / (sample * 2) >= edge) {
        sample *= 2
    }

    return sample
}

/* thumbnails stay small on screen */
const val THUMBNAIL_EDGE = 512

fun thumbnailSampleSize(width: Int, height: Int): Int = sampleSizeFor(width, height, THUMBNAIL_EDGE)

fun decodeThumbnail(bytes: ByteArray): ImageBitmap? {
    val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }

    BitmapFactory.decodeByteArray(bytes, 0, bytes.size, bounds)

    if (bounds.outWidth <= 0 || bounds.outHeight <= 0) {
        return null
    }

    val options = BitmapFactory.Options().apply { inSampleSize = thumbnailSampleSize(bounds.outWidth, bounds.outHeight) }

    return BitmapFactory.decodeByteArray(bytes, 0, bytes.size, options)?.asImageBitmap()
}

fun decodeBytes(bytes: ByteArray, edge: Int): ImageBitmap? {
    val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }

    BitmapFactory.decodeByteArray(bytes, 0, bytes.size, bounds)

    if (bounds.outWidth <= 0 || bounds.outHeight <= 0) {
        return null
    }

    val options = BitmapFactory.Options().apply { inSampleSize = sampleSizeFor(bounds.outWidth, bounds.outHeight, edge) }

    return BitmapFactory.decodeByteArray(bytes, 0, bytes.size, options)?.asImageBitmap()
}

fun decodeFullImage(file: File, edge: Int = FULL_IMAGE_EDGE): ImageBitmap? {
    val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }

    BitmapFactory.decodeFile(file.path, bounds)

    if (bounds.outWidth <= 0 || bounds.outHeight <= 0) {
        return null
    }

    val options = BitmapFactory.Options().apply {
        inSampleSize = sampleSizeFor(bounds.outWidth, bounds.outHeight, edge)
    }

    return BitmapFactory.decodeFile(file.path, options)?.let { upright(it, file).asImageBitmap() }
}

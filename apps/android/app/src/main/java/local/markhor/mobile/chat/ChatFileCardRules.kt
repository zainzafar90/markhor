package local.markhor.mobile.chat

import local.markhor.mobile.core.FileCardFile
import local.markhor.mobile.core.FileCardKind
import java.util.Locale

/* fixed before the image loads: no layout shift */
const val TILE_WIDTH_DP = 280
const val TILE_HEIGHT_DP = 180
const val TILE_EDGE_PX = 840
val MAX_IMAGE_BYTES = 8uL * 1024uL * 1024uL

/* the server serves images up to the cap */
fun loadsAsImage(file: FileCardFile): Boolean = file.kind == FileCardKind.IMAGE && file.size <= MAX_IMAGE_BYTES

/* decimal units, like the iPhone */
fun fileSizeText(bytes: ULong): String {
    val value = bytes.toDouble()

    return when {
        value < 1_000 -> "$bytes bytes"
        value < 1_000_000 -> String.format(Locale.US, "%.0f KB", value / 1_000)
        value < 1_000_000_000 -> String.format(Locale.US, "%.1f MB", value / 1_000_000)
        else -> String.format(Locale.US, "%.2f GB", value / 1_000_000_000)
    }
}

const val PAGE_UNSUPPORTED_TEXT = "Open on another device to play"

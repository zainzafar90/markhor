package local.markhor.mobile.composer

import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.unit.dp
import local.markhor.mobile.chat.ChatActions
import local.markhor.mobile.design.Design

fun isImageMime(mime: String): Boolean = mime.startsWith("image/")

private fun stagedLabel(item: Staged): String = when {
    item.failed -> "${item.name} (failed)"
    item.id == null -> "${item.name}…"
    else -> item.name
}

/* thumbnail decodes off main in ChatActions, cached there */
@Composable
fun ComposerStagedChip(item: Staged, actions: ChatActions, onRemove: () -> Unit) {
    val image by produceState<ImageBitmap?>(null, item.id, item.isImage) {
        value = item.id?.takeIf { item.isImage }?.let { actions.thumbnail(it) }
    }

    Row(verticalAlignment = Alignment.CenterVertically) {
        image?.let {
            Image(it, item.name, Modifier.size(36.dp).clip(RoundedCornerShape(Design.radii.chip.dp)), contentScale = ContentScale.Crop)
        }

        ComposerChip("${stagedLabel(item)}  ✕", onRemove)
    }
}

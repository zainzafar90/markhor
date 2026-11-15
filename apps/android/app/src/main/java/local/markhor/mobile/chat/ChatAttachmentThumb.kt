package local.markhor.mobile.chat

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.AttachmentView
import local.markhor.mobile.design.Design

/* loads only while the row is on screen */
@Composable
fun ChatAttachmentThumb(file: AttachmentView, actions: ChatRowActions, modifier: Modifier = Modifier, side: Dp = 96.dp) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.chip.dp)
    val image by produceState<ImageBitmap?>(null, file.attachmentId) { value = actions.thumbnail(file.attachmentId) }

    Box(
        modifier.size(side).clip(shape)
            .background(colors.panel)
            .border(1.dp, colors.strongLine, shape)
            .clickable(role = Role.Button, onClickLabel = "Open ${file.name}") { actions.openImage(file) },
    ) {
        image?.let { Image(it, file.name, Modifier.fillMaxSize(), contentScale = ContentScale.Crop) }
    }
}

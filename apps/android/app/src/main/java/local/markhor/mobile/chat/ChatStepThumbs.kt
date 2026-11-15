package local.markhor.mobile.chat

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.StepImages
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

fun moreImagesText(more: UInt): String? = if (more == 0u) null else "+$more"

/* kept pictures beside the step */
@Composable
fun ChatStepThumbs(images: StepImages, actions: ChatRowActions) {
    if (images.shown.isEmpty()) {
        return
    }

    Row(horizontalArrangement = Arrangement.spacedBy(4.dp), verticalAlignment = Alignment.CenterVertically) {
        images.shown.forEach { ChatAttachmentThumb(it, actions, Modifier, 28.dp) }
        moreImagesText(images.more)?.let { ZText(it, TextKind.Meta, Design.colors.muted) }
    }
}

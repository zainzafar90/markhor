package local.markhor.mobile.chat

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.AttachmentView
import local.markhor.mobile.core.UploadPhase
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText

private val OUTER = 16.dp
private val INNER = 4.dp

fun uploadFraction(phase: UploadPhase): Float? = when (phase) {
    is UploadPhase.Uploading -> if (phase.total == 0uL) null else (phase.sent.toFloat() / phase.total.toFloat()).coerceIn(0f, 1f)
    UploadPhase.Ready -> 1f
    is UploadPhase.Failed -> null
}

/* sent pictures, one grid above the bubble */
@Composable
fun ChatImageGrid(images: List<AttachmentView>, actions: ChatRowActions, modifier: Modifier = Modifier) {
    BoxWithConstraints(modifier) {
        val plan = ImageGridLayout.plan(images.size, maxWidth.value)

        Box(Modifier.size(plan.width.dp, plan.height.dp)) {
            plan.cells.forEach { cell ->
                val file = images[cell.index]
                val outer = outerCorners(cell.index, images.size)

                ImageTile(file, cell.hidden, outer, actions, Modifier.offset(cell.x.dp, cell.y.dp).size(cell.width.dp, cell.height.dp))
            }
        }
    }
}

@Composable
private fun ImageTile(file: AttachmentView, hidden: Int, outer: OuterCorners, actions: ChatRowActions, modifier: Modifier) {
    val colors = Design.colors
    val shape = RoundedCornerShape(
        if (outer.topStart) OUTER else INNER,
        if (outer.topEnd) OUTER else INNER,
        if (outer.bottomEnd) OUTER else INNER,
        if (outer.bottomStart) OUTER else INNER,
    )
    val image by produceState<ImageBitmap?>(null, file.attachmentId) { value = actions.thumbnail(file.attachmentId) }

    Box(
        modifier.clip(shape).background(colors.panel).border(1.dp, colors.line, shape)
            .clickable(role = Role.Button, onClickLabel = "Open ${file.name}") { actions.openImage(file) },
    ) {
        image?.let { Image(it, file.name, Modifier.fillMaxSize(), contentScale = ContentScale.Crop) }
        UploadMark(file.upload)

        if (hidden > 0) {
            Box(Modifier.fillMaxSize().background(Color.Black.copy(alpha = 0.55f)), Alignment.Center) {
                ZText("+$hidden", TextKind.BodyStrong, Color.White)
            }
        }
    }
}

/* nothing once the picture has landed */
@Composable
private fun UploadMark(phase: UploadPhase) {
    val colors = Design.colors

    when (phase) {
        UploadPhase.Ready -> Unit
        is UploadPhase.Failed -> Box(Modifier.fillMaxSize().background(Color.Black.copy(alpha = 0.45f)), Alignment.Center) {
            ZIcon(Icon.Alert, colors.failed, size = 22.dp)
        }
        is UploadPhase.Uploading -> Box(Modifier.fillMaxSize().background(Color.Black.copy(alpha = 0.35f)), Alignment.Center) {
            val fraction = uploadFraction(phase)

            if (fraction == null) {
                CircularProgressIndicator(Modifier.size(22.dp), Color.White, 2.dp)
            } else {
                CircularProgressIndicator({ fraction }, Modifier.size(22.dp), Color.White, 2.dp)
            }
        }
    }
}

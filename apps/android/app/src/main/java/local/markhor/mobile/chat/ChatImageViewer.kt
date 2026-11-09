package local.markhor.mobile.chat

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.detectTransformGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import kotlin.math.max
import kotlin.math.min
import local.markhor.mobile.ask.Load
import local.markhor.mobile.ask.rememberLoad
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.IconTap
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

private const val MAX_ZOOM = 4f
private const val DOUBLE_TAP_ZOOM = 2.5f

/* a zoomed image never pans past its own edge */
fun clampPan(pan: Offset, scale: Float, size: IntSize, image: IntSize): Offset {
    val fit = min(size.width.toFloat() / image.width, size.height.toFloat() / image.height)
    val x = max(0f, image.width * fit * scale - size.width) / 2f
    val y = max(0f, image.height * fit * scale - size.height) / 2f

    return Offset(pan.x.coerceIn(-x, x), pan.y.coerceIn(-y, y))
}

@Composable
fun ChatImageViewer(id: String, name: String, actions: ChatActions, onClose: () -> Unit) {
    val dir = LocalContext.current.cacheDir
    val load by rememberLoad(id, { actions.fullImage(id, dir) }, ::failureMessage)

    Dialog(onClose, DialogProperties(usePlatformDefaultWidth = false)) {
        Box(Modifier.fillMaxSize().background(Design.colors.ground), contentAlignment = Alignment.Center) {
            when (val state = load) {
                Load.Loading -> ZText("Loading…", TextKind.Meta, Design.colors.muted)
                is Load.Failed -> ZText(state.message, TextKind.Body, Design.colors.muted, Modifier.padding(24.dp))
                is Load.Ready -> ZoomableImage(state.value, name)
            }

            IconTap(Icon.Close, "Close", onClose, Modifier.align(Alignment.TopEnd).statusBarsPadding())
        }
    }
}

@Composable
private fun ZoomableImage(image: ImageBitmap, name: String) {
    var scale by remember { mutableFloatStateOf(1f) }
    var pan by remember { mutableStateOf(Offset.Zero) }
    var size by remember { mutableStateOf(IntSize.Zero) }
    val imageSize = IntSize(image.width, image.height)

    Image(
        image, name,
        Modifier.fillMaxSize().onSizeChanged { size = it }
            .pointerInput(Unit) {
                detectTapGestures(onDoubleTap = {
                    scale = if (scale > 1f) 1f else DOUBLE_TAP_ZOOM
                    pan = clampPan(pan, scale, size, imageSize)
                })
            }
            .pointerInput(Unit) {
                detectTransformGestures { _, shift, zoom, _ ->
                    scale = (scale * zoom).coerceIn(1f, MAX_ZOOM)
                    pan = clampPan(pan + shift * scale, scale, size, imageSize)
                }
            }
            .graphicsLayer(scaleX = scale, scaleY = scale, translationX = pan.x, translationY = pan.y),
        contentScale = ContentScale.Fit,
    )
}

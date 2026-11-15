package local.markhor.mobile.chat

import androidx.compose.foundation.Image
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.calculatePan
import androidx.compose.foundation.gestures.calculateZoom
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.positionChanged
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.unit.IntSize
import kotlin.math.max
import kotlin.math.min

private const val MAX_ZOOM = 4f
private const val DOUBLE_TAP_ZOOM = 2.5f

/* a zoomed image never pans past its own edge */
fun clampPan(pan: Offset, scale: Float, size: IntSize, image: IntSize): Offset {
    val fit = min(size.width.toFloat() / image.width, size.height.toFloat() / image.height)
    val x = max(0f, image.width * fit * scale - size.width) / 2f
    val y = max(0f, image.height * fit * scale - size.height) / 2f

    return Offset(pan.x.coerceIn(-x, x), pan.y.coerceIn(-y, y))
}

/* one finger at fit scale is left for the pager */
fun takesGesture(scale: Float, pointers: Int): Boolean = scale > 1f || pointers > 1

@Composable
fun ZoomableImage(image: ImageBitmap, name: String) {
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
                awaitEachGesture {
                    awaitFirstDown(requireUnconsumed = false)

                    do {
                        val event = awaitPointerEvent()

                        if (takesGesture(scale, event.changes.size)) {
                            scale = (scale * event.calculateZoom()).coerceIn(1f, MAX_ZOOM)
                            pan = clampPan(pan + event.calculatePan() * scale, scale, size, imageSize)
                            event.changes.forEach { if (it.positionChanged()) it.consume() }
                        }
                    } while (event.changes.any { it.pressed })
                }
            }
            .graphicsLayer(scaleX = scale, scaleY = scale, translationX = pan.x, translationY = pan.y),
        contentScale = ContentScale.Fit,
    )
}

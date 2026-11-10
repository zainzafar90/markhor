package local.markhor.mobile.design

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Density

/* multiplies the system font scale, never replaces it */
enum class TextSize(val label: String, val factor: Float) {
    Small("Small", 0.9f),
    Standard("Standard", 1f),
    Large("Large", 1.15f),
    Larger("Larger", 1.3f),
}

val LocalTextSize = staticCompositionLocalOf { TextSize.Standard }

fun scaledFont(systemScale: Float, size: TextSize): Float = systemScale * size.factor

@Composable
fun ChatTextScale(size: TextSize, content: @Composable () -> Unit) {
    val base = LocalDensity.current

    CompositionLocalProvider(LocalDensity provides Density(base.density, scaledFont(base.fontScale, size))) {
        content()
    }
}

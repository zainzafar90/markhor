package local.markhor.mobile.design

import android.app.Activity
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.platform.LocalView
import androidx.core.view.WindowCompat

val LocalColors = staticCompositionLocalOf { DesignColors(R4.night) }
val LocalRadii = staticCompositionLocalOf { R4.soft }
val LocalHaptics = compositionLocalOf { Haptics.None }

object Design {
    val colors: DesignColors
        @Composable get() = LocalColors.current

    val radii: R4Radii
        @Composable get() = LocalRadii.current
}

@Composable
fun MarkhorTheme(appearance: Appearance, content: @Composable () -> Unit) {
    val palette = paletteFor(appearance.theme, isSystemInDarkTheme())
    val colors = remember(palette) { DesignColors(palette) }
    val radii = remember(appearance.roundness) { radiiFor(appearance.roundness) }
    val haptics = rememberHaptics(appearance.haptics)

    BarsFollowGround(colors)

    CompositionLocalProvider(
        LocalColors provides colors,
        LocalRadii provides radii,
        LocalHaptics provides haptics,
        LocalTextSize provides appearance.textSize,
        LocalCodeFont provides appearance.codeFont,
        LocalToolDisplay provides appearance.toolDisplay,
        LocalDiffColours provides appearance.diffColours,
    ) {
        MaterialTheme(colorScheme = materialScheme(colors), content = content)
    }
}

@Composable
private fun BarsFollowGround(colors: DesignColors) {
    val view = LocalView.current

    SideEffect {
        val window = (view.context as? Activity)?.window ?: return@SideEffect
        val controller = WindowCompat.getInsetsController(window, view)

        controller.isAppearanceLightStatusBars = colors.light
        controller.isAppearanceLightNavigationBars = colors.light
    }
}

private fun materialScheme(colors: DesignColors) = if (colors.light) {
    lightColorScheme(primary = colors.text, onPrimary = colors.ground, surface = colors.panel, onSurface = colors.text, background = colors.ground, onBackground = colors.text)
} else {
    darkColorScheme(primary = colors.text, onPrimary = colors.ground, surface = colors.panel, onSurface = colors.text, background = colors.ground, onBackground = colors.text)
}

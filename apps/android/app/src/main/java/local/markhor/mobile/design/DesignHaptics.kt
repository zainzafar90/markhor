package local.markhor.mobile.design

import android.os.Build
import android.view.HapticFeedbackConstants
import android.view.View
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalView

enum class Haptic { Allow, Deny, Warning, Tick, Stop }

class Haptics private constructor(private val view: View?) {
    fun play(kind: Haptic) {
        view?.performHapticFeedback(constant(kind))
    }

    companion object {
        val None = Haptics(null)

        fun on(view: View) = Haptics(view)
    }
}

private fun constant(kind: Haptic): Int = when (kind) {
    Haptic.Allow -> if (Build.VERSION.SDK_INT >= 30) HapticFeedbackConstants.CONFIRM else HapticFeedbackConstants.VIRTUAL_KEY
    Haptic.Deny -> if (Build.VERSION.SDK_INT >= 30) HapticFeedbackConstants.REJECT else HapticFeedbackConstants.LONG_PRESS
    Haptic.Warning -> if (Build.VERSION.SDK_INT >= 30) HapticFeedbackConstants.REJECT else HapticFeedbackConstants.LONG_PRESS
    Haptic.Tick -> HapticFeedbackConstants.CLOCK_TICK
    Haptic.Stop -> HapticFeedbackConstants.LONG_PRESS
}

@Composable
fun rememberHaptics(enabled: Boolean): Haptics {
    val view = LocalView.current

    return remember(view, enabled) { if (enabled) Haptics.on(view) else Haptics.None }
}

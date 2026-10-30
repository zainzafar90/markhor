package local.markhor.mobile.design

import android.provider.Settings
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext

/* the system animation scale is the reduce-motion switch */
@Composable
fun reduceMotion(): Boolean {
    val resolver = LocalContext.current.contentResolver

    return remember(resolver) {
        Settings.Global.getFloat(resolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f
    }
}

const val FadeMillis = 150

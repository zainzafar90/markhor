package local.markhor.mobile.chat

import android.os.Build
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.activity.compose.LocalActivity

/* X8: recents shows window background; API 33+ */
@Composable
fun ChatRecentsCover() {
    val activity = LocalActivity.current

    DisposableEffect(activity) {
        if (Build.VERSION.SDK_INT >= 33) {
            activity?.setRecentsScreenshotEnabled(false)
        }

        onDispose {
            if (Build.VERSION.SDK_INT >= 33) {
                activity?.setRecentsScreenshotEnabled(true)
            }
        }
    }
}

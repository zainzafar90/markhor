package local.markhor.mobile.chat

import android.app.Activity
import android.os.Build
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.ui.platform.LocalContext

/* X8: recents shows the window background, not the chat; API 33+ only */
@Composable
fun ChatRecentsCover() {
    val activity = LocalContext.current as? Activity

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

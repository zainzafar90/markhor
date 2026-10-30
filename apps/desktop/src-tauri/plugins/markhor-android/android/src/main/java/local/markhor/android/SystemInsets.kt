package local.markhor.android

import android.app.Activity
import android.content.res.Configuration
import android.view.ViewGroup
import android.webkit.WebView
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat

private fun isNight(activity: Activity): Boolean =
    activity.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK ==
        Configuration.UI_MODE_NIGHT_YES

/* webview ignores padding; margins inset it */
fun padForSystemBars(activity: Activity, webView: WebView) {
    val types = WindowInsetsCompat.Type.systemBars() or
        WindowInsetsCompat.Type.displayCutout() or
        WindowInsetsCompat.Type.ime()

    ViewCompat.setOnApplyWindowInsetsListener(webView) { view, insets ->
        val bars = insets.getInsets(types)
        val controller = WindowCompat.getInsetsController(activity.window, view)

        controller.isAppearanceLightStatusBars = !isNight(activity)
        controller.isAppearanceLightNavigationBars = !isNight(activity)
        val params = view.layoutParams as? ViewGroup.MarginLayoutParams

        params?.setMargins(bars.left, bars.top, bars.right, bars.bottom)
        view.layoutParams = params
        WindowInsetsCompat.CONSUMED
    }
    ViewCompat.requestApplyInsets(webView)
}

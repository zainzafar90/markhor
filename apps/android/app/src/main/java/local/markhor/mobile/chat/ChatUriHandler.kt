package local.markhor.mobile.chat

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.util.Log
import androidx.browser.customtabs.CustomTabsIntent
import androidx.compose.ui.platform.UriHandler
import local.markhor.mobile.core.chatFileLink

/* links open in browser or in-app only (X7) */
class ChatUriHandler(
    private val context: Context,
    private val openFile: (String) -> Unit = {},
    private val openChat: (String) -> Unit,
) : UriHandler {
    override fun openUri(uri: String) {
        chatFileLink(uri)?.let {
            openFile(it)
            return
        }

        val decision = decideLink(uri)

        when (decision.target) {
            LinkTarget.Browser -> browse(uri)
            LinkTarget.Chat -> decision.chatId?.let(openChat)
            LinkTarget.File -> Log.w("MarkhorChat", "blocked file link")
            LinkTarget.Blocked -> Log.w("MarkhorChat", "blocked link scheme")
        }
    }

    private fun browse(uri: String) {
        val intent = CustomTabsIntent.Builder().build().intent.apply {
            data = Uri.parse(uri)
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }

        try {
            context.startActivity(intent)
        } catch (_: android.content.ActivityNotFoundException) {
            Log.w("MarkhorChat", "no browser for link")
        }
    }
}

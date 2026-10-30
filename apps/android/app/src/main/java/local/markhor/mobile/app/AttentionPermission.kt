package local.markhor.mobile.app

import android.Manifest
import android.content.Context
import android.os.Build
import local.markhor.mobile.core.CardStatus
import local.markhor.mobile.core.InboxSnapshot

private const val PREFS = "markhor.notices"
private const val LEFT = "left-while-running"
private const val ASKED = "asked"

/* asked once, on the first return after leaving with a chat running */
fun permissionOwed(leftWhileRunning: Boolean, asked: Boolean): Boolean = leftWhileRunning && !asked

/* a running chat on the shelf is still running */
fun chatRunning(inbox: InboxSnapshot): Boolean =
    (inbox.cards + inbox.shelf).any { it.status == CardStatus.WORKING }

fun noteLeft(context: Context, chatRunning: Boolean) {
    val prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    if (chatRunning && !prefs.getBoolean(ASKED, false)) {
        prefs.edit().putBoolean(LEFT, true).apply()
    }
}

fun askNoticesIfOwed(context: Context, request: (String) -> Unit) {
    if (Build.VERSION.SDK_INT < 33) {
        return
    }

    val prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    if (permissionOwed(prefs.getBoolean(LEFT, false), prefs.getBoolean(ASKED, false))) {
        prefs.edit().putBoolean(ASKED, true).putBoolean(LEFT, false).apply()
        request(Manifest.permission.POST_NOTIFICATIONS)
    }
}

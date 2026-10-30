package local.markhor.mobile.app

import android.Manifest
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import local.markhor.mobile.R
import local.markhor.mobile.core.AttentionAlert

private const val CHANNEL = "attention"

/* a notice never names a chat; titles come from the first message */
const val NOTICE_TITLE = "Markhor"

fun noticeText(alert: AttentionAlert): String = if (alert.failed) "A chat failed" else "A chat needs you"

fun noticeLink(chatId: String, pairingId: String): String = "markhor://chat/$chatId?p=$pairingId"

/* zenro:// notices raised before the rename still open */
val LinkSchemes = listOf("markhor", "zenro")

/* a tagged link opens only for its pairing; a plain link always opens */
fun chatIdFor(link: String, currentPairing: String?): String? {
    val rest = LinkSchemes.firstNotNullOfOrNull { scheme ->
        link.removePrefix("$scheme://chat/").takeIf { it != link }
    } ?: return null
    val id = rest.substringBefore('?')
    val tagged = rest.takeIf { "?p=" in it }?.substringAfter("?p=")?.substringBefore('&')

    return id.takeIf { it.isNotEmpty() && '/' !in it && currentPairing != null && (tagged == null || tagged == currentPairing) }
}

/* a blocked channel swallows a notify, so it cannot count as told */
fun channelBlocked(importance: Int?): Boolean = importance == NotificationManager.IMPORTANCE_NONE

private fun canPost(context: Context): Boolean {
    val granted = Build.VERSION.SDK_INT < 33 ||
        ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED

    return granted && NotificationManagerCompat.from(context).areNotificationsEnabled()
}

/* one per chat; a newer notice replaces the old; returns the ones posted */
fun postAttention(context: Context, alerts: List<AttentionAlert>): List<AttentionAlert> {
    if (alerts.isEmpty() || !canPost(context)) {
        return emptyList()
    }

    val manager = context.getSystemService(NotificationManager::class.java)

    manager.createNotificationChannel(NotificationChannel(CHANNEL, "Needs you", NotificationManager.IMPORTANCE_DEFAULT))

    if (channelBlocked(manager.getNotificationChannel(CHANNEL)?.importance)) {
        return emptyList()
    }

    return alerts.filter { alert ->
        val open = Intent(Intent.ACTION_VIEW, Uri.parse(noticeLink(alert.id, alert.pairingId)), context, MainActivity::class.java)
        val tap = PendingIntent.getActivity(context, alert.id.hashCode(), open, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        val notice = NotificationCompat.Builder(context, CHANNEL)
            .setSmallIcon(R.drawable.icon_alert)
            .setContentTitle(NOTICE_TITLE)
            .setContentText(noticeText(alert))
            .setContentIntent(tap)
            .setAutoCancel(true)
            .build()

        runCatching { manager.notify(alert.id, 0, notice) }.isSuccess
    }
}

fun removeAttention(context: Context, alerts: List<AttentionAlert>) {
    val manager = context.getSystemService(NotificationManager::class.java)

    alerts.forEach { manager.cancel(it.id, 0) }
}

/* the pairing changed: nothing from the old one stays */
fun clearAttention(context: Context) {
    context.getSystemService(NotificationManager::class.java).cancelAll()
}

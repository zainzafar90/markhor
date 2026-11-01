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
import local.markhor.mobile.servers.noticeLink
import local.markhor.mobile.servers.noticeTag
import local.markhor.mobile.servers.tagBelongs

private const val CHANNEL = "attention"

/* notices never name a chat */
const val NOTICE_TITLE = "Markhor"

fun noticeText(alert: AttentionAlert): String = if (alert.failed) "A chat failed" else "A chat needs you"

/* blocked channel swallows notify; not counted told */
fun channelBlocked(importance: Int?): Boolean = importance == NotificationManager.IMPORTANCE_NONE

private fun canPost(context: Context): Boolean {
    val granted = Build.VERSION.SDK_INT < 33 ||
        ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED

    return granted && NotificationManagerCompat.from(context).areNotificationsEnabled()
}

/* one per chat; newer replaces older */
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
        val tap = PendingIntent.getActivity(context, noticeTag(alert.id, alert.pairingId).hashCode(), open, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        val notice = NotificationCompat.Builder(context, CHANNEL)
            .setSmallIcon(R.drawable.icon_alert)
            .setContentTitle(NOTICE_TITLE)
            .setContentText(noticeText(alert))
            .setContentIntent(tap)
            .setAutoCancel(true)
            .build()

        runCatching { manager.notify(noticeTag(alert.id, alert.pairingId), 0, notice) }.isSuccess
    }
}

fun removeAttention(context: Context, alerts: List<AttentionAlert>) {
    val manager = context.getSystemService(NotificationManager::class.java)

    alerts.forEach { manager.cancel(noticeTag(it.id, it.pairingId), 0) }
}

/* null clears every server's notices */
fun clearAttention(context: Context, pairingIds: Set<String>? = null) {
    val manager = context.getSystemService(NotificationManager::class.java)

    if (pairingIds == null) {
        manager.cancelAll()
        return
    }

    manager.activeNotifications
        .filter { it.tag != null && tagBelongs(it.tag, pairingIds) }
        .forEach { manager.cancel(it.tag, it.id) }
}

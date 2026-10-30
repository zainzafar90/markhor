package local.zenro.mobile.app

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
import local.zenro.mobile.R
import local.zenro.mobile.core.AttentionAlert

private const val CHANNEL = "attention"

/* the chat title is the headline; the words of a chat never leave the app */
fun noticeText(alert: AttentionAlert): String = if (alert.failed) "Failed" else "Needs you"

fun noticeLink(chatId: String): String = "zenro://chat/$chatId"

private fun canPost(context: Context): Boolean {
    val granted = Build.VERSION.SDK_INT < 33 ||
        ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED

    return granted && NotificationManagerCompat.from(context).areNotificationsEnabled()
}

/* one per chat; a newer notice for the same chat replaces the old */
fun postAttention(context: Context, alerts: List<AttentionAlert>) {
    if (alerts.isEmpty() || !canPost(context)) {
        return
    }

    val manager = context.getSystemService(NotificationManager::class.java)

    manager.createNotificationChannel(NotificationChannel(CHANNEL, "Needs you", NotificationManager.IMPORTANCE_DEFAULT))
    alerts.forEach { alert ->
        val open = Intent(Intent.ACTION_VIEW, Uri.parse(noticeLink(alert.id)), context, MainActivity::class.java)
        val tap = PendingIntent.getActivity(context, alert.id.hashCode(), open, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        val notice = NotificationCompat.Builder(context, CHANNEL)
            .setSmallIcon(R.drawable.icon_alert)
            .setContentTitle(alert.title)
            .setContentText(noticeText(alert))
            .setContentIntent(tap)
            .setAutoCancel(true)
            .build()

        manager.notify(alert.id, 0, notice)
    }
}

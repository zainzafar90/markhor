package local.markhor.mobile.composer

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.IBinder
import androidx.core.app.ServiceCompat
import java.util.concurrent.atomic.AtomicInteger

private const val CHANNEL = "delivery"
private const val STOP = "stop"

/* A5: keeps the process alive while a send is in flight */
class ComposerDeliveryService : Service() {
    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val manager = getSystemService(NotificationManager::class.java)

        manager.createNotificationChannel(NotificationChannel(CHANNEL, "Sending", NotificationManager.IMPORTANCE_MIN))

        val note = Notification.Builder(this, CHANNEL)
            .setSmallIcon(android.R.drawable.stat_sys_upload)
            .setContentTitle("Sending to your agent")
            .setOngoing(true)
            .build()

        ServiceCompat.startForeground(this, 41, note, ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC)

        if (intent?.action == STOP) {
            stopForeground(STOP_FOREGROUND_REMOVE)
            stopSelf()
        }

        return START_NOT_STICKY
    }
}

object ComposerDelivery {
    private val active = AtomicInteger(0)

    fun begin(context: Context) {
        if (active.getAndIncrement() == 0) {
            runCatching { context.startForegroundService(Intent(context, ComposerDeliveryService::class.java)) }
        }
    }

    fun end(context: Context) {
        if (active.decrementAndGet() <= 0) {
            active.set(0)
            /* a stop is a start too, so startForeground always runs first */
            runCatching { context.startForegroundService(Intent(context, ComposerDeliveryService::class.java).setAction(STOP)) }
        }
    }
}

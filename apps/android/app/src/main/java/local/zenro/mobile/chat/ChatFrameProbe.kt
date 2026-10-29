package local.zenro.mobile.chat

import android.app.Activity
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.util.Log
import android.view.FrameMetrics
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.ui.platform.LocalContext

/* emulator proxy for S15: logs frame times to logcat tag ZenroFrames */
@Composable
fun ChatFrameProbe(enabled: Boolean) {
    val activity = LocalContext.current as? Activity

    DisposableEffect(activity, enabled) {
        if (!enabled || activity == null || Build.VERSION.SDK_INT < 24) {
            return@DisposableEffect onDispose {}
        }

        val frames = ArrayList<Long>()
        val listener = android.view.Window.OnFrameMetricsAvailableListener { _, metrics, _ ->
            frames.add(metrics.getMetric(FrameMetrics.TOTAL_DURATION))
        }
        val handler = Handler(Looper.getMainLooper())

        val tick = object : Runnable {
            override fun run() {
                if (frames.size > 5) {
                    Log.i("ZenroFrames", summarize(frames))
                    frames.clear()
                }

                handler.postDelayed(this, 2_000)
            }
        }

        activity.window.addOnFrameMetricsAvailableListener(listener, handler)
        handler.postDelayed(tick, 2_000)

        onDispose {
            handler.removeCallbacks(tick)
            activity.window.removeOnFrameMetricsAvailableListener(listener)
        }
    }
}

fun summarize(nanos: List<Long>): String {
    if (nanos.isEmpty()) {
        return "frames=0"
    }

    val ms = nanos.map { it / 1_000_000.0 }.sorted()
    val over = { limit: Double -> ms.count { it > limit } }

    return "frames=${ms.size} p50=%.1f p90=%.1f p99=%.1f max=%.1f over16.7=%d over32=%d"
        .format(ms[ms.size / 2], ms[ms.size * 9 / 10], ms[ms.size * 99 / 100], ms.last(), over(16.7), over(32.0))
}

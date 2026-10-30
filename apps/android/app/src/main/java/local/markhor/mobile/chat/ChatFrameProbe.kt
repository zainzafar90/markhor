package local.markhor.mobile.chat

import android.app.Activity
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.util.Log
import android.view.FrameMetrics
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.ui.platform.LocalContext

/* emulator proxy for S15: logs frame times to logcat tag MarkhorFrames */
@Composable
fun ChatFrameProbe(enabled: Boolean) {
    val activity = LocalContext.current as? Activity

    DisposableEffect(activity, enabled) {
        if (!enabled || activity == null || Build.VERSION.SDK_INT < 24) {
            return@DisposableEffect onDispose {}
        }

        val frames = ArrayList<Long>()
        val parts = ArrayList<LongArray>()
        val listener = android.view.Window.OnFrameMetricsAvailableListener { _, metrics, _ ->
            frames.add(metrics.getMetric(FrameMetrics.TOTAL_DURATION))
            parts.add(longArrayOf(metrics.getMetric(FrameMetrics.LAYOUT_MEASURE_DURATION), metrics.getMetric(FrameMetrics.DRAW_DURATION), metrics.getMetric(FrameMetrics.SWAP_BUFFERS_DURATION), metrics.getMetric(FrameMetrics.INPUT_HANDLING_DURATION) + metrics.getMetric(FrameMetrics.ANIMATION_DURATION), metrics.getMetric(FrameMetrics.SYNC_DURATION) + metrics.getMetric(FrameMetrics.COMMAND_ISSUE_DURATION)))
        }
        val handler = Handler(Looper.getMainLooper())

        val tick = object : Runnable {
            override fun run() {
                if (frames.size > 5) {
                    Log.i("MarkhorFrames", summarize(frames) + " " + breakdown(parts))
                    frames.clear()
                    parts.clear()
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

/* mean ms of layout+measure, draw, swap per frame */
fun breakdown(parts: List<LongArray>): String {
    if (parts.isEmpty()) {
        return ""
    }

    val mean = { at: Int -> parts.sumOf { it[at] } / parts.size / 1_000_000.0 }

    return "layout=%.1f draw=%.1f swap=%.1f input+anim=%.1f sync+cmd=%.1f".format(mean(0), mean(1), mean(2), mean(3), mean(4))
}

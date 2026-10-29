package local.zenro.android

import android.content.Context
import android.os.Build
import android.os.VibrationEffect
import android.os.Vibrator
import android.os.VibratorManager

class Vibration(private val context: Context) {
    fun play(kind: String) {
        val effect = effectFor(kind) ?: throw IllegalArgumentException("Unknown haptic kind.")
        val vibrator = vibrator()

        if (vibrator.hasVibrator()) {
            vibrator.vibrate(effect)
        }
    }

    private fun effectFor(kind: String): VibrationEffect? = when (kind) {
        "send" -> tick(VibrationEffect.EFFECT_TICK, 12, 60)
        "stop" -> tick(VibrationEffect.EFFECT_CLICK, 25, 140)
        "approve" -> VibrationEffect.createWaveform(
            longArrayOf(0, 15, 60, 25),
            intArrayOf(0, 120, 0, 200),
            -1,
        )
        else -> null
    }

    /* predefined effects follow system haptic settings (API 29+) */
    private fun tick(predefined: Int, millis: Long, amplitude: Int): VibrationEffect =
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            VibrationEffect.createPredefined(predefined)
        } else {
            VibrationEffect.createOneShot(millis, amplitude)
        }

    private fun vibrator(): Vibrator =
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            context.getSystemService(VibratorManager::class.java).defaultVibrator
        } else {
            @Suppress("DEPRECATION")
            context.getSystemService(Context.VIBRATOR_SERVICE) as Vibrator
        }
}

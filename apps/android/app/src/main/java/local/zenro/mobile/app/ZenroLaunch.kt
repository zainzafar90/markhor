package local.zenro.mobile.app

import android.content.Intent

/* demo and screen extras exist for emulator runs */
data class Launch(val demo: Boolean, val screen: String?) {
    companion object {
        val Live = Launch(demo = false, screen = null)

        fun from(intent: Intent?, firstStart: Boolean): Launch {
            if (intent == null) {
                return Live
            }

            val screen = intent.getStringExtra("screen")

            return Launch(
                demo = intent.getBooleanExtra("demo", false),
                screen = if (firstStart) screen else null,
            )
        }
    }
}

/* only a zenro://pair link is read from a deep link */
fun pairLinkOf(intent: Intent?): String? {
    val data = intent?.data ?: return null

    return if (data.scheme == "zenro" && data.host == "pair") data.toString() else null
}

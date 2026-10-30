package local.markhor.mobile.app

import android.content.Intent

/* demo and screen extras exist for emulator runs */
data class Launch(val demo: Boolean, val screen: String?, val lab: Boolean = false, val probe: Boolean = false) {
    companion object {
        val Live = Launch(demo = false, screen = null)

        fun from(intent: Intent?, firstStart: Boolean): Launch {
            if (intent == null) {
                return Live
            }

            val screen = intent.getStringExtra("screen")

            val lab = intent.getBooleanExtra("lab", false)

            return Launch(
                demo = intent.getBooleanExtra("demo", false) || lab,
                screen = if (firstStart) screen else null,
                lab = firstStart && lab,
                probe = intent.getBooleanExtra("probe", false),
            )
        }
    }
}

/* only a markhor://pair link is read from a deep link */
fun pairLinkOf(intent: Intent?): String? {
    val data = intent?.data ?: return null

    return if (data.scheme in LinkSchemes && data.host == "pair") data.toString() else null
}

/* markhor://chat/<id>?p=<pairing> opens that chat, only for that pairing */
fun chatLinkOf(intent: Intent?, currentPairing: String?): String? {
    val data = intent?.data ?: return null

    return if (data.scheme in LinkSchemes && data.host == "chat") chatIdFor(data.toString(), currentPairing) else null
}

package local.markhor.mobile.app

import android.content.Intent
import local.markhor.mobile.servers.LinkScheme

/* demo and screen extras exist for emulator runs */
data class Launch(
    val demo: Boolean,
    val screen: String?,
    val lab: Boolean = false,
    val probe: Boolean = false,
    val servers: UInt = 1u,
) {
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
                servers = intent.getIntExtra("servers", 1).coerceIn(1, 2).toUInt(),
            )
        }
    }
}

/* only markhor://pair links are read */
fun pairLinkOf(intent: Intent?): String? {
    val data = intent?.data ?: return null

    return if (data.scheme == LinkScheme && data.host == "pair") data.toString() else null
}

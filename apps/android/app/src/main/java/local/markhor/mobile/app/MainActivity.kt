/* Derived from Zeron (MIT, © 2026 Wing) */
package local.markhor.mobile.app

import android.content.Intent
import android.graphics.Color
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts

class MainActivity : ComponentActivity() {
    private val model: MarkhorModel get() = (application as MarkhorApplication).model
    private val notices = registerForActivityResult(ActivityResultContracts.RequestPermission()) { }
    private var network: NetworkWatch? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge(
            statusBarStyle = SystemBarStyle.auto(Color.TRANSPARENT, Color.TRANSPARENT),
            navigationBarStyle = SystemBarStyle.auto(Color.TRANSPARENT, Color.TRANSPARENT),
        )

        if (Build.VERSION.SDK_INT >= 29) {
            window.isNavigationBarContrastEnforced = false
        }

        val launch = Launch.from(intent, firstStart = savedInstanceState == null)

        model.start(launch)
        model.openLink(pairLinkOf(intent))
        chatLinkOf(intent, model.pairingId())?.let { model.chatTarget.value = it }
        intent.data = null
        setContent { MarkhorRoot(model, launch) }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)

        /* a re-sent demo launch must not be dropped by singleTop */
        val launch = Launch.from(intent, firstStart = true)

        if (launch.demo) {
            model.start(launch)
            model.resume()

            if (launch.lab) {
                model.chatTarget.value = "lab-600"
            }
        }

        model.openLink(pairLinkOf(intent))
        chatLinkOf(intent, model.pairingId())?.let { model.chatTarget.value = it }
        intent.data = null
    }

    override fun onUserInteraction() {
        super.onUserInteraction()
        model.noteInput()
    }

    override fun onStart() {
        super.onStart()
        cancelAttentionChecks(this)
        model.resume()
        network = NetworkWatch(this) { model.core?.networkChanged() }
        askNoticesIfOwed(this) { notices.launch(it) }
    }

    override fun onStop() {
        network?.stop()
        network = null
        model.suspend()

        if (!model.launch.demo) {
            noteLeft(this, chatRunning(model.inbox.value))

            if (shouldScheduleChecks(model.pairedHost() != null, model.launch.demo)) {
                scheduleAttentionChecks(this)
            }
        }

        super.onStop()
    }
}

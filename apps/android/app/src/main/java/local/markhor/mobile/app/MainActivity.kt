/* Derived from Zeron (MIT, © 2026 Wing) */
package local.markhor.mobile.app

import android.content.Intent
import android.graphics.Color
import android.net.Uri
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.core.content.IntentCompat
import androidx.activity.result.contract.ActivityResultContracts
import local.markhor.mobile.newchat.newChatPrefill
import local.markhor.mobile.newchat.sharedPrefill
import local.markhor.mobile.servers.ChatRef
import local.markhor.mobile.servers.LinkScheme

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
        openChatLink()
        openNewChatLink()
        openInboxLink()
        if (savedInstanceState == null) openShare()
        intent.data = null
        setContent { MarkhorRoot(model, launch) }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)

        /* singleTop must not drop a re-sent demo launch */
        val launch = Launch.from(intent, firstStart = true)

        if (launch.demo) {
            model.start(launch)
            model.resume()

            if (launch.lab) {
                model.chatTarget.value = ChatRef(model.firstServerId(), "lab-600")
            }
        }

        model.openLink(pairLinkOf(intent))
        openChatLink()
        openNewChatLink()
        openInboxLink()
        openShare()
        intent.data = null
    }

    /* handled once; never read as a link */
    private fun openShare() {
        val shared = intent ?: return
        val uris = if (shared.action == Intent.ACTION_SEND_MULTIPLE) {
            IntentCompat.getParcelableArrayListExtra(shared, Intent.EXTRA_STREAM, Uri::class.java).orEmpty()
        } else {
            listOfNotNull(IntentCompat.getParcelableExtra(shared, Intent.EXTRA_STREAM, Uri::class.java))
        }

        sharedPrefill(shared.action, shared.getCharSequenceExtra(Intent.EXTRA_TEXT)?.toString(), uris.map { it.toString() })
            ?.let { model.newChatRequests.request(it) }
        shared.action = null
    }

    private fun openInboxLink() {
        if (isInboxLink(intent?.data?.toString())) model.inboxRequests.request()
    }

    private fun openNewChatLink() {
        newChatPrefill(intent?.data?.toString())?.let { model.newChatRequests.request(it) }
    }

    /* a gone server's notice opens nothing */
    private fun openChatLink() {
        val link = intent?.data?.takeIf { it.scheme == LinkScheme && it.host == "chat" } ?: return

        model.chatLinkTarget(link.toString())?.let { model.chatTarget.value = it }
    }

    override fun onUserInteraction() {
        super.onUserInteraction()
        model.noteInput()
    }

    override fun onStart() {
        super.onStart()
        cancelAttentionChecks(this)
        model.resume()
        network = NetworkWatch(this) { model.networkChanged() }
        askNoticesIfOwed(this) { notices.launch(it) }
    }

    override fun onStop() {
        network?.stop()
        network = null
        model.suspend()

        if (!model.launch.demo) {
            noteLeft(this, chatRunning(model.inbox.value))

            if (shouldScheduleChecks(model.hasServers(), model.launch.demo)) {
                scheduleAttentionChecks(this)
            }
        }

        super.onStop()
    }
}

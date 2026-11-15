/* Derived from Zeron (MIT, © 2026 Wing) */
package local.markhor.mobile.chat

import android.os.Handler
import android.os.Looper
import android.view.Choreographer
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import local.markhor.mobile.core.ChatChangeSet
import local.markhor.mobile.core.ChatSubscription
import local.markhor.mobile.core.CoreException
import local.markhor.mobile.core.ChatHandle
import local.markhor.mobile.core.ChatHeader
import local.markhor.mobile.core.ChatListener
import local.markhor.mobile.core.ChatRow
import local.markhor.mobile.core.ChatSettingsView

/* row deltas apply once per frame */
class ChatModel(val handle: ChatHandle) : ChatListener {
    private val main = Handler(Looper.getMainLooper())
    private val rows = ChatRowStore()
    private var revision = 0uL
    private var pending = ChatChangeSet(rows = false, header = false, composer = false, settings = false)
    private var subscription: ChatSubscription? = null
    private var scheduled = false
    private var closed = false

    var header by mutableStateOf<ChatHeader?>(null)
        private set
    var settings by mutableStateOf(handle.settings())
        private set
    var hasOlder by mutableStateOf(false)
        private set
    var composerTick by mutableIntStateOf(0)
        private set

    val reasoningOpen = androidx.compose.runtime.mutableStateMapOf<String, Boolean>()
    val artifacts = ChatArtifactsState()

    /* the last model activity this notice was waved away for */
    var cacheDismissedFor by mutableStateOf<String?>(null)
    val toolGroupOpen = androidx.compose.runtime.mutableStateMapOf<String, Boolean>()

    val keys: List<String> get() = rows.keys

    fun row(key: String): ChatRow? = rows.get(key)

    fun rowList(): List<ChatRow> = keys.mapNotNull(::row)

    var failure by mutableStateOf<String?>(null)
        private set

    fun start() {
        try {
            subscription = handle.subscribe(this)
        } catch (error: CoreException) {
            failure = failureMessage(error)
        }
    }

    /* core thread calls; hop to main, wait frame */
    override fun onChatChange(changes: ChatChangeSet) {
        main.post { note(changes) }
    }

    fun close() {
        closed = true
        subscription?.cancel()
    }

    private fun note(changes: ChatChangeSet) {
        pending = merge(pending, changes)

        if (!scheduled && !closed) {
            scheduled = true
            Choreographer.getInstance().postFrameCallback { flush() }
        }
    }

    private fun flush() {
        scheduled = false

        val changes = pending

        pending = ChatChangeSet(rows = false, header = false, composer = false, settings = false)

        if (closed) {
            return
        }

        if (changes.rows) {
            pullRows()
        }

        if (changes.header) {
            header = runCatching { handle.header() }.getOrNull()
        }

        if (changes.settings) {
            settings = handle.settings()
            handle.takeModelNote()?.let { failure = it }
        }

        hasOlder = handle.hasOlder()
        composerTick += 1
    }

    private fun pullRows() {
        val delta = handle.rowsSince(revision)

        if (delta.reset) {
            rows.reset(delta.keys, handle::rows)
        } else {
            rows.apply(delta.removed, delta.inserted.map { it.key to it.index.toInt() }, delta.updated, handle::rows)
        }

        revision = delta.revision
    }
}

private fun merge(a: ChatChangeSet, b: ChatChangeSet) = ChatChangeSet(
    rows = a.rows || b.rows,
    header = a.header || b.header,
    composer = a.composer || b.composer,
    settings = a.settings || b.settings,
)

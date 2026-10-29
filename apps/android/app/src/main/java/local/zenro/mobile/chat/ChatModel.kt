/* Derived from Zeron (MIT, © 2026 Wing) */
package local.zenro.mobile.chat

import android.os.Handler
import android.os.Looper
import android.view.Choreographer
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import local.zenro.mobile.core.ChatChange
import local.zenro.mobile.core.ChatHandle
import local.zenro.mobile.core.ChatHeader
import local.zenro.mobile.core.ChatListener
import local.zenro.mobile.core.ChatRow
import local.zenro.mobile.core.ChatSettingsView

/* republishes one chat's core state on main; row deltas apply once per frame */
class ChatModel(val handle: ChatHandle) : ChatListener {
    private val main = Handler(Looper.getMainLooper())
    private val rows = ChatRowStore()
    private var revision = 0uL
    private var pending = mutableSetOf<ChatChange>()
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

    val keys: List<String> get() = rows.keys

    fun row(key: String): ChatRow? = rows.get(key)

    fun start() {
        handle.subscribe(this)
    }

    /* the core thread calls this; hop to main, then wait for a frame */
    override fun onChatChange(change: ChatChange) {
        main.post { note(change) }
    }

    fun close() {
        closed = true
    }

    private fun note(change: ChatChange) {
        pending += change

        if (!scheduled && !closed) {
            scheduled = true
            Choreographer.getInstance().postFrameCallback { flush() }
        }
    }

    private fun flush() {
        scheduled = false

        val changes = pending

        pending = mutableSetOf()

        if (closed) {
            return
        }

        if (ChatChange.ROWS in changes) {
            pullRows()
        }

        if (ChatChange.HEADER in changes) {
            header = runCatching { handle.header() }.getOrNull()
        }

        if (ChatChange.SETTINGS in changes) {
            settings = handle.settings()
        }

        hasOlder = handle.hasOlder()
        composerTick += 1
    }

    private fun pullRows() {
        val delta = handle.rowsSince(revision)

        if (delta.reset) {
            rows.reset(handle.rowKeys(), handle::rows)
        } else {
            rows.apply(delta.removed, delta.inserted.map { it.key to it.index.toInt() }, delta.updated, handle::rows)
        }

        revision = delta.revision
    }
}

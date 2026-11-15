/* Derived from Zeron (MIT, © 2026 Wing) */
package local.markhor.mobile.composer

import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.TextFieldValue
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import local.markhor.mobile.chat.ChatActions
import local.markhor.mobile.chat.ChatModel
import local.markhor.mobile.chat.failureMessage
import local.markhor.mobile.core.ComposerState
import local.markhor.mobile.core.QueuedMessage
import local.markhor.mobile.core.SendMode
import local.markhor.mobile.core.AttachmentView
import local.markhor.mobile.core.SendResolution

data class Staged(val localId: Long, val name: String, val id: String?, val failed: Boolean = false, val preview: ImageBitmap? = null)

/* files of a refused send return to the composer */
fun stagedAgain(files: List<AttachmentView>, nextId: () -> Long): List<Staged> =
    files.map { Staged(nextId(), it.name, it.attachmentId) }

class ComposerModel(
    private var chat: ChatModel,
    private var actions: ChatActions,
    private val appScope: CoroutineScope,
    private val context: Context,
) {
    var value by mutableStateOf(TextFieldValue(runCatching { chat.handle.draft() }.getOrDefault("")))
        private set
    private var inFlight: SubmittedSpan? = null
    var text: String
        get() = value.text
        set(next) = change(TextFieldValue(next, TextRange(next.length)))

    fun change(next: TextFieldValue) {
        inFlight?.note(value, next)
        value = next
    }
    /* layout switch shares one composer */
    fun rebind(next: ChatModel, nextActions: ChatActions) {
        chat = next
        actions = nextActions
    }

    fun flushDraft() {
        actions.saveDraft(text)
    }

    fun draftProblem(): String? = runCatching { chat.handle.draftProblem() }.getOrNull()
    var mode by mutableStateOf<SendMode?>(null)
    var error by mutableStateOf<String?>(null)
    var busy by mutableStateOf(false)
        private set
    val staged = mutableStateListOf<Staged>().apply {
        addAll(stagedAgain(runCatching { chat.handle.draftFiles() }.getOrDefault(emptyList()), ::nextLocalId))
    }

    /* an Edit is still discarding its held send */
    var recovering by mutableStateOf(false)
        private set

    /* a send waiting on uploads; the text stays in the field */
    var holding by mutableStateOf<SendMode?>(null)
        private set
    private var heldSent: () -> Unit = {}

    val readyIds: List<String> get() = staged.mapNotNull { it.id }
    val uploading: Boolean get() = staged.any { it.id == null && !it.failed }

    fun state(): ComposerState? =
        runCatching { chat.handle.composerState(text, readyIds.size.toUInt()) }.getOrNull()

    fun setAsideSaved() {
        error = null
        runCatching { chat.handle.setAsideSavedMessages() }.onFailure { error = failureMessage(it) }
    }

    fun prefill(start: String) {
        text = start
    }

    fun send(mode: SendMode, onSent: () -> Unit) {
        val submitted = text
        val body = submitted.trim()
        val ids = readyIds

        if (holding != null) {
            holding = null

            return
        }

        if (busy || recovering || (body.isEmpty() && staged.isEmpty())) {
            return
        }

        if (uploading) {
            holding = mode
            heldSent = onSent

            return
        }

        val runState = state()

        val span = SubmittedSpan(submitted)

        busy = true
        error = null
        inFlight = span
        appScope.launch {
            ComposerDelivery.begin(context)
            actions.send(body, ids, mode, expectedRunId(runState, mode))
                .onSuccess { clear(span, ids); onSent() }
                .onFailure { error = failureMessage(it) }
            ComposerDelivery.end(context)
            inFlight = null
            busy = false
        }
    }

    fun dismissCacheNotice() {
        chat.cacheDismissedFor = chat.header?.lastModelAt
    }

    fun compactFirst() {
        dismissCacheNotice()
        error = null
        appScope.launch { actions.send("/compact", emptyList(), SendMode.QUEUE, null).onFailure { error = failureMessage(it) } }
    }

    fun closingReply(blockId: String, index: Int) {
        error = null
        appScope.launch { actions.sendClosingReply(blockId, index).onFailure { error = failureMessage(it) } }
    }

    /* failed cancel or resend shows under queue */
    fun resolve(id: String, action: SendResolution) {
        error = null
        appScope.launch { actions.resolve(id, action).onFailure { error = failureMessage(it) } }
    }

    /* text and files are saved before the held send goes */
    fun edit(message: QueuedMessage) {
        val next = editedText(text, message.text)

        error = null

        val files = actions.heldFiles(message.commandId, next).getOrElse { error = failureMessage(it); return }

        text = next
        recovering = true
        discardKeeping(message.commandId, files)
    }

    private fun discardKeeping(id: String, files: List<AttachmentView>) {
        appScope.launch {
            actions.resolve(id, SendResolution.DISCARD)
                .onSuccess { staged.addAll(stagedAgain(files, ::nextLocalId)) }
                .onFailure { error = failureMessage(it) }
            recovering = false
        }
    }

    /* null on success, else the message to show */
    suspend fun editQueued(id: String, text: String): String? = actions.editQueued(id, text).exceptionOrNull()?.let(::failureMessage)

    fun sendNow(id: String, runId: String?) {
        error = null
        appScope.launch { actions.sendNow(id, runId).onFailure { error = failureMessage(it) } }
    }

    fun sendText(body: String, mode: SendMode, onSent: () -> Unit) {
        val keep = text

        text = body
        send(mode) { text = keep; onSent() }
    }

    fun stage(item: Staged) {
        staged.add(item)
    }

    fun finish(localId: Long, result: Result<String>) {
        val at = staged.indexOfFirst { it.localId == localId }

        if (at < 0) {
            return
        }

        result
            .onSuccess { staged[at] = staged[at].copy(id = it) }
            .onFailure { staged[at] = staged[at].copy(failed = true); error = failureMessage(it) }

        settleHold()
    }

    private fun settleHold() {
        val mode = holding ?: return

        when (holdOutcome(staged.toList(), text)) {
            HoldOutcome.Wait -> Unit
            HoldOutcome.Drop -> holding = null
            HoldOutcome.Release -> {
                holding = null
                send(mode, heldSent)
            }
        }
    }

    fun preview(localId: Long, image: ImageBitmap) {
        val at = staged.indexOfFirst { it.localId == localId }

        if (at >= 0) {
            staged[at] = staged[at].copy(preview = image)
        }
    }

    fun unstage(item: Staged, scope: CoroutineScope) {
        staged.remove(item)
        item.id?.let { scope.launch { actions.removeAttachment(it) } }
        settleHold()
    }

    private fun clear(span: SubmittedSpan, ids: List<String>) {
        text = span.unsentAfter(text)
        staged.removeAll { it.id in ids }
        actions.saveDraft(text)
    }
}

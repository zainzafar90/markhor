package local.markhor.mobile.ask

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.userText
import local.markhor.mobile.core.ApprovalDetail
import local.markhor.mobile.core.CoreException
import local.markhor.mobile.design.Haptic
import local.markhor.mobile.design.Haptics

/* decides an approval; Deny needs no detail, it fetches the id itself */
class ApprovalDecider(
    private val model: MarkhorModel,
    private val chatId: String,
    private val knownId: String?,
    private val detail: ApprovalDetail?,
    private val haptics: Haptics,
    private val scope: CoroutineScope,
    private val onClose: () -> Unit,
) {
    var busy by mutableStateOf(false)
        private set
    var error by mutableStateOf<String?>(null)
        private set

    fun decide(allow: Boolean) {
        if (busy) {
            return
        }

        busy = true
        error = null
        scope.launch {
            val id = if (allow) detail?.approvalId else denyId()

            if (id != null) {
                send(id, allow)
            }

            busy = false
        }
    }

    /* the card's id needs no detail; the fetch is a fallback only */
    private suspend fun denyId(): String? =
        knownId ?: detail?.approvalId ?: model.approvalDetail(chatId).fold({ it.approvalId }, { fail(it); null })

    private suspend fun send(id: String, allow: Boolean) {
        model.decideApproval(id, allow).fold(
            onSuccess = {
                haptics.play(if (allow) Haptic.Allow else Haptic.Deny)
                onClose()
            },
            onFailure = {
                fail(it)

                if (it is CoreException.NotPending) {
                    onClose()
                }
            },
        )
    }

    private fun fail(cause: Throwable) {
        error = (cause as? CoreException)?.let(::userText) ?: "Could not send the decision."
    }
}

@Composable
fun rememberApprovalDecider(
    model: MarkhorModel,
    chatId: String,
    knownId: String?,
    detail: ApprovalDetail?,
    haptics: Haptics,
    scope: CoroutineScope,
    onClose: () -> Unit,
): ApprovalDecider = remember(model, chatId, knownId, detail, haptics) {
    ApprovalDecider(model, chatId, knownId, detail, haptics, scope, onClose)
}

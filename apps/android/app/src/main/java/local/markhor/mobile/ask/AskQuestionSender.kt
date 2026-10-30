package local.markhor.mobile.ask

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import local.markhor.mobile.app.userText
import local.markhor.mobile.core.CoreException
import local.markhor.mobile.design.Haptic
import local.markhor.mobile.design.Haptics

/* one answer or skip at a time; failures stay on the sheet */
class QuestionSender(
    private val haptics: Haptics,
    private val scope: CoroutineScope,
    private val onClose: () -> Unit,
) {
    var busy by mutableStateOf(false)
        private set
    var error by mutableStateOf<String?>(null)
        private set

    fun send(work: suspend () -> Result<Unit>) {
        if (busy) {
            return
        }

        busy = true
        error = null
        scope.launch {
            work().fold(
                onSuccess = {
                    haptics.play(Haptic.Tick)
                    onClose()
                },
                onFailure = { error = (it as? CoreException)?.let(::userText) ?: "Could not send that." },
            )
            busy = false
        }
    }
}

@Composable
fun rememberQuestionSender(model: Any, haptics: Haptics, scope: CoroutineScope, onClose: () -> Unit): QuestionSender =
    remember(model, haptics) { QuestionSender(haptics, scope, onClose) }

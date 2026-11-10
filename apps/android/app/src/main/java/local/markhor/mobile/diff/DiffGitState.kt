package local.markhor.mobile.diff

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.chat.failureMessage
import local.markhor.mobile.core.GitAnswer
import local.markhor.mobile.core.GitOutcome
import local.markhor.mobile.servers.ChatRef

/* owned by sheet; survives file navigation */
class DiffGitState(
    private val model: MarkhorModel,
    private val ref: ChatRef,
    private val scope: CoroutineScope,
    private val onCommitted: suspend () -> Unit,
) {
    var message by mutableStateOf("")
    var busy by mutableStateOf(false)
        private set
    var confirming by mutableStateOf(false)
    var notice by mutableStateOf<String?>(null)
        private set
    var problem by mutableStateOf<String?>(null)
        private set
    var asked by mutableStateOf<GitStep?>(null)
        private set
    var question by mutableStateOf<String?>(null)
        private set

    var locked by mutableStateOf(false)
        private set

    fun lock(on: Boolean) {
        locked = on
        if (on) {
            dismissQuestion()
            confirming = false
        }
    }

    fun dismissQuestion() {
        asked = null
        question = null
    }

    fun run(step: GitStep, answer: GitAnswer) {
        if (locked) return

        scope.launch {
            busy = true
            notice = null
            problem = null
            dismissQuestion()
            model.sendGit(ref, step, answer).onSuccess {
                when (val result = gitResult(it, step)) {
                    is GitResult.Ask -> {
                        asked = step
                        question = result.question
                    }
                    is GitResult.Notice -> {
                        notice = result.text
                        if (step is GitStep.Commit) {
                            if (it == GitOutcome.Done) message = ""
                            onCommitted()
                        }
                    }
                }
            }.onFailure { problem = failureMessage(it) }
            busy = false
        }
    }
}

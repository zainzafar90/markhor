package local.markhor.mobile.pullrequest

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import local.markhor.mobile.ask.AskOtherField
import local.markhor.mobile.deck.failureText
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZButton
import local.markhor.mobile.design.ZText

private enum class Step { Idle, Writing, Confirming }

/* one write at a time; a success reloads the detail once */
@Composable
fun PullRequestActions(feed: PullRequestFeed, number: ULong, head: String, onDone: () -> Unit) {
    val scope = rememberCoroutineScope()
    var step by remember { mutableStateOf(Step.Idle) }
    var text by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    val enabled = buttonsEnabled(busy)

    fun run(call: suspend () -> Result<Unit>) {
        if (busy) return

        busy = true
        error = null
        scope.launch {
            call().fold(
                onSuccess = { step = Step.Idle; text = ""; onDone() },
                onFailure = { error = failureText(it) },
            )
            busy = false
        }
    }

    fun send() {
        val check = checkComment(text)

        when (val problem = commentProblem(check)) {
            null -> run { feed.comment(number, head, (check as CommentCheck.Ready).text) }
            else -> error = problem
        }
    }

    Column(Modifier.fillMaxWidth().padding(vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        if (step == Step.Writing) AskOtherField(text, enabled = !busy) { text = it }
        if (step == Step.Confirming) ZText("Approve this pull request?", TextKind.BodyStrong, Design.colors.text)
        error?.let { ZText(it, TextKind.Meta, Design.colors.failed) }

        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            when (step) {
                Step.Idle -> {
                    ZButton("Comment", ButtonKind.Secondary, { step = Step.Writing }, Modifier.weight(1f))
                    ZButton("Approve", ButtonKind.Secondary, { step = Step.Confirming }, Modifier.weight(1f))
                }
                Step.Writing -> {
                    ZButton("Cancel", ButtonKind.Secondary, { step = Step.Idle; error = null }, Modifier.weight(1f), enabled)
                    ZButton("Send", ButtonKind.Primary, ::send, Modifier.weight(1f), enabled)
                }
                Step.Confirming -> {
                    ZButton("Cancel", ButtonKind.Secondary, { step = Step.Idle; error = null }, Modifier.weight(1f), enabled)
                    ZButton("Approve", ButtonKind.Primary, { run { feed.approve(number, head) } }, Modifier.weight(1f), enabled)
                }
            }
        }
    }
}

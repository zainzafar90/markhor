package local.markhor.mobile.diff

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.chat.failureMessage
import local.markhor.mobile.core.GitAnswer
import local.markhor.mobile.core.GitOutcome
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZButton
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.styleOf
import local.markhor.mobile.servers.ChatRef

/* commit and push run only on a tap */
@Composable
fun DiffGitBar(model: MarkhorModel, ref: ChatRef, onCommitted: suspend () -> Unit) {
    val scope = rememberCoroutineScope()
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.card.dp)
    var message by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    var confirming by remember { mutableStateOf(false) }
    var notice by remember { mutableStateOf<String?>(null) }
    var problem by remember { mutableStateOf<String?>(null) }
    var asked by remember { mutableStateOf<GitStep?>(null) }
    var question by remember { mutableStateOf<String?>(null) }

    fun run(step: GitStep, answer: GitAnswer) {
        scope.launch {
            busy = true; notice = null; problem = null; asked = null; question = null
            model.sendGit(ref, step, answer).onSuccess {
                when (val result = gitResult(it, step)) {
                    is GitResult.Ask -> { asked = step; question = result.question }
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

    Column(Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 10.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        BasicTextField(
            value = message,
            onValueChange = { message = it },
            readOnly = busy,
            textStyle = styleOf(TextKind.Body, colors.text),
            cursorBrush = SolidColor(colors.text),
            modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 52.dp)
                .background(colors.ground, shape).border(1.dp, colors.strongLine, shape),
            decorationBox = { inner ->
                Box(Modifier.padding(14.dp)) {
                    if (message.isEmpty()) ZText("Commit message", TextKind.Body, colors.faint)
                    inner()
                }
            },
        )

        val step = asked
        if (question != null && step != null) {
            ZText(question.orEmpty(), TextKind.BodyStrong, colors.text)
            ZButton("Continue on this branch", ButtonKind.Primary, { run(step, GitAnswer.CONFIRMED) }, Modifier.fillMaxWidth(), enabled = !busy)
            ZButton("Branch off first", ButtonKind.Secondary, { run(step, GitAnswer.BRANCH_OFF) }, Modifier.fillMaxWidth(), enabled = !busy)
            ZButton("Cancel", ButtonKind.Secondary, { asked = null; question = null }, Modifier.fillMaxWidth())
        } else if (confirming) {
            ZText("Push this branch to its remote?", TextKind.BodyStrong, colors.text)
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                ZButton("Cancel", ButtonKind.Secondary, { confirming = false }, Modifier.weight(1f))
                ZButton("Push", ButtonKind.Primary, {
                    confirming = false
                    run(GitStep.Push, GitAnswer.ASK)
                }, Modifier.weight(1f), enabled = !busy)
            }
        } else {
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                ZButton("Commit all", ButtonKind.Primary, {
                    run(GitStep.Commit(message), GitAnswer.ASK)
                }, Modifier.weight(1f), enabled = canCommit(message, busy))
                ZButton("Push", ButtonKind.Secondary, { confirming = true }, Modifier.weight(1f), enabled = !busy)
            }
        }

        problem?.let { ZText(it, TextKind.Meta, colors.failed) }
            ?: notice?.let { ZText(it, TextKind.Meta, colors.muted) }
    }
}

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
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.GitAnswer
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZButton
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.styleOf

/* commit and push run only on a tap */
@Composable
fun DiffGitBar(git: DiffGitState) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.card.dp)
    val message = git.message
    val busy = git.busy || git.locked
    val question = git.question
    val notice = git.notice
    val problem = git.problem

    Column(Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 10.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        BasicTextField(
            value = message,
            onValueChange = { git.message = it },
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

        val step = git.asked
        if (question != null && step != null) {
            ZText(question.orEmpty(), TextKind.BodyStrong, colors.text)
            ZButton("Continue on this branch", ButtonKind.Primary, { git.run(step, GitAnswer.CONFIRMED) }, Modifier.fillMaxWidth(), enabled = !busy)
            ZButton("Branch off first", ButtonKind.Secondary, { git.run(step, GitAnswer.BRANCH_OFF) }, Modifier.fillMaxWidth(), enabled = !busy)
            ZButton("Cancel", ButtonKind.Secondary, { git.dismissQuestion() }, Modifier.fillMaxWidth())
        } else if (git.confirming) {
            ZText("Push this branch to its remote?", TextKind.BodyStrong, colors.text)
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                ZButton("Cancel", ButtonKind.Secondary, { git.confirming = false }, Modifier.weight(1f))
                ZButton("Push", ButtonKind.Primary, {
                    git.confirming = false
                    git.run(GitStep.Push, GitAnswer.ASK)
                }, Modifier.weight(1f), enabled = !busy)
            }
        } else {
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                ZButton("Commit all", ButtonKind.Primary, {
                    git.run(GitStep.Commit(message), GitAnswer.ASK)
                }, Modifier.weight(1f), enabled = canCommit(message, busy))
                ZButton("Push", ButtonKind.Secondary, { git.confirming = true }, Modifier.weight(1f), enabled = !busy)
            }
        }

        problem?.let { ZText(it, TextKind.Meta, colors.failed) }
            ?: notice?.let { ZText(it, TextKind.Meta, colors.muted) }
    }
}

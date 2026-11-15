package local.markhor.mobile.chat

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Row
import androidx.compose.ui.semantics.Role
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import local.markhor.mobile.core.ChatHeader
import local.markhor.mobile.core.WaitState
import local.markhor.mobile.core.compactingLine
import local.markhor.mobile.core.thinkingLine
import local.markhor.mobile.core.waitWord
import local.markhor.mobile.core.wakesInLabel
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.reduceMotion

fun waitText(phrase: WaitPhrase, still: Boolean): String = when (phrase) {
    WaitPhrase.Queued -> "Queued"
    is WaitPhrase.Word -> waitWord(phrase.turn, phrase.elapsedMs.toULong(), still)
    is WaitPhrase.Compacting -> compactingLine(phrase.elapsedS.toULong())
    is WaitPhrase.Thinking -> thinkingLine(phrase.elapsedS.toULong(), phrase.thoughtS.toULong(), phrase.idleMs.toULong())
}

fun showsStatusLine(wait: WaitState, header: ChatHeader?): Boolean =
    wait != WaitState.None || (header?.backgroundRunning ?: 0u) > 0u || header?.wakeupAt != null

@Composable
fun ChatStatusLine(wait: WaitState, header: ChatHeader?, modifier: Modifier = Modifier, onTasks: () -> Unit = {}) {
    val colors = Design.colors
    val still = reduceMotion()
    val clock = remember { ChatWaitClock(System.currentTimeMillis()) }
    var now by remember { mutableLongStateOf(System.currentTimeMillis()) }

    remember(wait) { clock.observe(wait, System.currentTimeMillis()); wait }

    LaunchedEffect(Unit) {
        while (true) {
            delay(1_000)
            now = System.currentTimeMillis()
        }
    }

    val phrase = clock.phrase(now)
    val wakeup = header?.wakeupAt?.let { wakesInLabel(it, now.toULong()) }
    val tasks = backgroundLineText((header?.backgroundRunning ?: 0u).toInt(), wakeup)
    val spoken = listOfNotNull(phrase?.let { "Waiting for the agent" }, tasks).joinToString(", ")

    Row(
        modifier.fillMaxWidth().heightIn(min = 32.dp).then(if (tasks == null) Modifier else Modifier.clickable(role = Role.Button, onClick = onTasks)).padding(horizontal = 4.dp).clearAndSetSemantics {
            contentDescription = spoken

            if (tasks != null) {
                onClick { onTasks(); true }
            }
        },
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (phrase != null) {
            if (phrase !is WaitPhrase.Queued) {
                ChatWaitMark(still)
            }

            val tone = if (phrase is WaitPhrase.Word) colors.accent else colors.muted

            ZText(waitText(phrase, still), TextKind.Meta, tone, Modifier.padding(start = if (phrase is WaitPhrase.Queued) 0.dp else 6.dp), maxLines = 1)
        }

        tasks?.let {
            ZText(if (phrase == null) it else "$DotSeparator$it", TextKind.Meta, if (phrase == null) colors.muted else colors.accent, maxLines = 1)
        }
    }
}

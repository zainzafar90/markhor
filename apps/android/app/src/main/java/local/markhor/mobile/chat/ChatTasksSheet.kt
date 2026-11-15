package local.markhor.mobile.chat

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import local.markhor.mobile.core.ChatHeader
import local.markhor.mobile.core.TaskLine
import local.markhor.mobile.core.wakesInLabel
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.SheetHeader
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZSheet
import local.markhor.mobile.design.ZText

/* follows the chat header while open */
@Composable
fun ChatTasksSheet(header: ChatHeader?, onClose: () -> Unit) {
    val colors = Design.colors
    var now by remember { mutableLongStateOf(System.currentTimeMillis()) }
    val tasks = header?.backgroundTasks.orEmpty()
    val more = unlistedText((header?.backgroundTotal ?: 0u).toInt(), tasks.size)

    LaunchedEffect(Unit) {
        while (true) {
            delay(30_000)
            now = System.currentTimeMillis()
        }
    }

    ZSheet(onClose) {
        SheetHeader("Background tasks", null, onClose)

        LazyColumn(Modifier.fillMaxWidth().navigationBarsPadding().padding(horizontal = 20.dp)) {
            item { Heading("Running") }

            items(tasks, key = { it.id }) { TaskRow(it, header?.wakeupAt, now) }

            more?.let { item { ZText(it, TextKind.Meta, colors.faint, Modifier.padding(vertical = 12.dp)) } }
        }
    }
}

@Composable
private fun TaskRow(task: TaskLine, wakeup: ULong?, now: Long) {
    val colors = Design.colors
    val second = if (task.id == WakeupTaskId && wakeup != null) wakesInLabel(wakeup, now.toULong()) else kindWord(task.kind)

    Column(Modifier.fillMaxWidth().padding(vertical = 12.dp).clearAndSetSemantics { contentDescription = "${task.description}, $second" }) {
        ZText(task.description, TextKind.Body, colors.text, maxLines = 1)
        ZText(second, TextKind.Meta, colors.muted, maxLines = 1)
    }
}

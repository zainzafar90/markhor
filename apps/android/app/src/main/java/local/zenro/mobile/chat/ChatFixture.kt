package local.zenro.mobile.chat

import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import kotlinx.coroutines.delay
import local.zenro.mobile.composer.ComposerModel
import local.zenro.mobile.composer.Staged
import local.zenro.mobile.core.RowBody
import local.zenro.mobile.core.SendMode

/* demo-only: stage a screenshot state, from `--es screen chat-queue:4` */
@Composable
fun ChatFixture(kind: String?, chat: ChatModel, composer: ComposerModel, list: LazyListState) {
    LaunchedEffect(kind) {
        delay(250)

        when (kind) {
            "chat-queue" -> listOf("Also update the README", "Then run the full suite").forEach { sendAndWait(composer, it) }
            "chat-steer" -> {
                composer.text = "Use the pinned clock instead"
                composer.mode = SendMode.STEER
            }
            "chat-reasoning" -> openReasoning(chat, list)
            "chat-staged" -> composer.stage(Staged(1, "build-log.txt", "demo-attachment"))
        }
    }
}

private suspend fun sendAndWait(composer: ComposerModel, text: String) {
    composer.text = text
    composer.send(SendMode.QUEUE) {}

    while (composer.busy) {
        delay(20)
    }
}

private suspend fun openReasoning(chat: ChatModel, list: LazyListState) {
    val shown = chat.keys.asReversed()
    val key = shown.firstOrNull { chat.row(it)?.body is RowBody.Reasoning } ?: return

    chat.reasoningOpen[key] = true
    list.scrollToItem(shown.indexOf(key))
}

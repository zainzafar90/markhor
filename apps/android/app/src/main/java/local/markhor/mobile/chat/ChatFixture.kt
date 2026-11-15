package local.markhor.mobile.chat

import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import kotlinx.coroutines.delay
import local.markhor.mobile.composer.ComposerModel
import local.markhor.mobile.composer.Staged
import local.markhor.mobile.core.RowBody
import local.markhor.mobile.core.SendMode
import local.markhor.mobile.core.WaitState
import local.markhor.mobile.core.galleryProjectItem

/* demo only: hold the status line for a screenshot */
fun fixtureWait(kind: String?): WaitState? = when (kind) {
    "chat-wait-word" -> WaitState.Word("demo")
    "chat-wait-thinking" -> WaitState.Thinking("demo", 12uL)
    "chat-wait-compacting" -> WaitState.Compacting("demo")
    else -> null
}

/* demo only: stage screenshot state */
@Composable
fun ChatFixture(kind: String?, chat: ChatModel, composer: ComposerModel, list: LazyListState, show: (ChatSheet) -> Unit) {
    LaunchedEffect(kind) {
        delay(250)

        when (kind) {
            "chat-queue" -> listOf("Also update the README", "Then run the full suite").forEach { sendAndWait(composer, it) }
            "chat-steer" -> {
                composer.text = "Use the pinned clock instead"
                composer.mode = SendMode.STEER
            }
            "chat-reasoning" -> openReasoning(chat, list)
            "chat-wait" -> {
                composer.text = "Add the settings row"
                composer.send(SendMode.QUEUE) {}
            }
            "chat-artifacts" -> show(ChatSheet.Artifacts)
            "chat-gallery" -> {
                delay(2_500)
                show(ChatSheet.Gallery(galleryProjectItem("shots/settings.png", "settings.png")))
            }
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

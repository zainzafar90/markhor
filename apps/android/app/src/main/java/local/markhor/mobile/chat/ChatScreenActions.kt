package local.markhor.mobile.chat

import androidx.compose.foundation.lazy.LazyListState
import local.markhor.mobile.composer.ComposerModel
import local.markhor.mobile.core.galleryAttachmentItem
import local.markhor.mobile.core.galleryProjectItem

/* reversed list: the status item sits at 0 */
fun rowIndex(display: List<String>, key: String, statusShown: Boolean): Int? =
    display.indexOf(key).takeIf { it >= 0 }?.let { it + if (statusShown) 1 else 0 }

suspend fun jumpToRow(state: LazyListState, display: List<String>, key: String, statusShown: Boolean) {
    rowIndex(display, key, statusShown)?.let { state.animateScrollToItem(it) }
}

fun rowActions(composer: ComposerModel, chat: ChatModel, actions: ChatActions, chatId: String, show: (ChatSheet) -> Unit, openChat: (String) -> Unit) = ChatRowActions(
    tool = { show(ChatSheet.Tool(it)) },
    copy = { show(ChatSheet.Copy(it)) },
    copyReply = { text, speech -> show(ChatSheet.Copy(text, speech.ifBlank { null })) },
    approval = { show(ChatSheet.Approval(it)) },
    question = { show(ChatSheet.Question(it)) },
    resolve = composer::resolve,
    openChat = openChat,
    updating = { chat.header?.updating == true },
    reasoningOpen = { chat.reasoningOpen[it] == true },
    toggleReasoning = { chat.reasoningOpen[it] = chat.reasoningOpen[it] != true },
    toolGroupOpen = { chat.toolGroupOpen[it] == true },
    toggleToolGroup = { chat.toolGroupOpen[it] = chat.toolGroupOpen[it] != true },
    thumbnail = actions::thumbnail,
    openImage = { show(ChatSheet.Gallery(galleryAttachmentItem(it.attachmentId, it.name))) },
    projectThumbnail = actions::projectThumbnail,
    openProjectImage = { path, name -> show(ChatSheet.Gallery(galleryProjectItem(path, name))) },
    openFile = { show(ChatSheet.Files(chatId, it)) },
)


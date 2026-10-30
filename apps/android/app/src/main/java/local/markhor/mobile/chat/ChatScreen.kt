/* Derived from Zeron (MIT, © 2026 Wing) */
package local.markhor.mobile.chat

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.launch
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.userText
import local.markhor.mobile.composer.ComposerBar
import local.markhor.mobile.composer.ComposerModel
import local.markhor.mobile.composer.LiveComposers
import local.markhor.mobile.core.CoreException
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

/* sends outlive the screen, so they run in a scope the screen does not own */
private val appScope = MainScope()

@Composable
fun ChatScreen(
    model: MarkhorModel,
    chatId: String,
    probe: Boolean,
    fixture: String?,
    onBack: () -> Unit,
    onOpenChat: (String) -> Unit,
    showBack: Boolean = true,
    live: LiveComposers<ComposerModel>? = null,
) {
    BackHandler(onBack = onBack)

    /* a new chat id starts every remembered thing over */
    key(chatId) {
        val opened = remember { model.openChat(chatId) }

        opened.fold(
            onSuccess = { handle -> ChatContent(model, chatId, remember(handle) { ChatModel(handle) }, probe, fixture, onBack, onOpenChat, showBack, live) },
            onFailure = { ChatOpenFailed(it, onBack) },
        )
    }
}

@Composable
private fun ChatContent(
    model: MarkhorModel,
    chatId: String,
    chat: ChatModel,
    probe: Boolean,
    fixture: String?,
    onBack: () -> Unit,
    onOpenChat: (String) -> Unit,
    showBack: Boolean,
    live: LiveComposers<ComposerModel>?,
) {
    val context = LocalContext.current
    val actions = remember(chat) { ChatActions(chat.handle) }
    val composer = remember(chat) {
        live?.acquire(chatId, { it.rebind(chat, actions) }) { ComposerModel(chat, actions, appScope, context.applicationContext) }
            ?: ComposerModel(chat, actions, appScope, context.applicationContext)
    }
    val listState = rememberLazyListState()
    val tail = remember { TailState() }
    val scope = rememberCoroutineScope()
    val focus = LocalFocusManager.current
    var sheet by remember { mutableStateOf<ChatSheet>(ChatSheet.None) }
    val rowActions = remember(chat, composer) { rowActions(composer, chat, { sheet = it }, onOpenChat) }

    DisposableEffect(chat) {
        chat.start()

        onDispose {
            composer.flushDraft()
            live?.release(chatId)
            chat.close()
        }
    }

    ChatRecentsCover()
    ChatFrameProbe(probe)
    ChatFixture(fixture, chat, composer, listState)

    CompositionLocalProvider(LocalUriHandler provides ChatUriHandler(context, onOpenChat)) {
        Column(Modifier.fillMaxSize().background(Design.colors.ground).imePadding()) {
            ChatTopBar(chat.header, onBack, onStop = { composer.state()?.stopRunId?.let { sheet = ChatSheet.Stop(it) } }, showBack = showBack)

            chat.failure?.let { ZText(it, TextKind.Meta, Design.colors.failed, Modifier.padding(16.dp)) }

            Box(Modifier.weight(1f).pointerInput(Unit) { detectTapGestures { focus.clearFocus() } }) {
                ChatRowList(chat, actions, rowActions, listState, tail, Modifier.fillMaxSize())
                ChatNewPill(
                    visible = !tail.following && tail.unseen > 0,
                    onClick = { scope.launch { listState.scrollToItem(0) } },
                    modifier = Modifier.align(Alignment.BottomCenter).padding(bottom = 12.dp),
                )
            }

            ComposerBar(chat, composer, actions) { sheet = it }
        }
    }

    ChatSheetHost(sheet, model, chat, actions) { sheet = ChatSheet.None }
}

private fun rowActions(composer: ComposerModel, chat: ChatModel, show: (ChatSheet) -> Unit, openChat: (String) -> Unit) = ChatRowActions(
    tool = { show(ChatSheet.Tool(it)) },
    copy = { show(ChatSheet.Copy(it)) },
    approval = { show(ChatSheet.Approval(it)) },
    question = { show(ChatSheet.Question(it)) },
    resolve = composer::resolve,
    openChat = openChat,
    updating = { chat.header?.updating == true },
    reasoningOpen = { chat.reasoningOpen[it] == true },
    toggleReasoning = { chat.reasoningOpen[it] = chat.reasoningOpen[it] != true },
)

@Composable
private fun ChatOpenFailed(error: Throwable, onBack: () -> Unit) {
    val text = (error as? CoreException)?.let(::userText) ?: "This chat could not be opened."

    Column(Modifier.fillMaxSize().background(Design.colors.ground)) {
        ChatTopBar(null, onBack, onStop = {})
        ZText(text, TextKind.Body, Design.colors.failed, Modifier.padding(20.dp))
    }
}

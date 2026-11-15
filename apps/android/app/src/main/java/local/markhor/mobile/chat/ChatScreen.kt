/* Derived from Zeron (MIT, © 2026 Wing) */
package local.markhor.mobile.chat

import local.markhor.mobile.app.openChat
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import local.markhor.mobile.speech.LocalSpeech
import local.markhor.mobile.speech.SpeechReader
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
import local.markhor.mobile.core.WaitState
import local.markhor.mobile.core.galleryAttachmentItem
import local.markhor.mobile.core.galleryProjectItem
import local.markhor.mobile.servers.ChatRef
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.LocalToolDisplay
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.foundation.lazy.LazyListState
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

/* sends outlive the screen; own scope */
private val appScope = MainScope()

@Composable
fun ChatScreen(
    model: MarkhorModel,
    ref: ChatRef,
    probe: Boolean,
    fixture: String?,
    onBack: () -> Unit,
    onOpenChat: (ChatRef) -> Unit,
    showBack: Boolean = true,
    live: LiveComposers<ComposerModel>? = null,
    inspector: Boolean = false,
) {
    BackHandler(onBack = onBack)

    /* new chat resets remembered state */
    key(ref) {
        val opened = remember { model.openChat(ref) }

        opened.fold(
            onSuccess = { handle ->
                val chat = remember(handle) { ChatModel(handle) }

                Row(Modifier.fillMaxSize()) {
                    Box(Modifier.weight(1f)) { ChatContent(model, ref, chat, probe, fixture, onBack, onOpenChat, showBack, live) }

                    if (inspector) {
                        ChatInspector(model, chat)
                    }
                }
            },
            onFailure = { ChatOpenFailed(it, onBack) },
        )
    }
}

@Composable
private fun ChatContent(
    model: MarkhorModel,
    ref: ChatRef,
    chat: ChatModel,
    probe: Boolean,
    fixture: String?,
    onBack: () -> Unit,
    onOpenChat: (ChatRef) -> Unit,
    showBack: Boolean,
    live: LiveComposers<ComposerModel>?,
) {
    val context = LocalContext.current
    val actions = remember(chat) { ChatActions(chat.handle, context.cacheDir) }
    val composer = remember(chat) {
        live?.acquire(ref.key, { it.rebind(chat, actions) }) { ComposerModel(chat, actions, appScope, context.applicationContext) }
            ?: ComposerModel(chat, actions, appScope, context.applicationContext)
    }
    val listState = rememberLazyListState()
    val wait = remember(chat.composerTick) { composer.state()?.wait ?: WaitState.None }
    val statusShown = showsStatusLine(wait, chat.header)
    val mode = LocalToolDisplay.current
    val tail = remember { TailState() }
    val scope = rememberCoroutineScope()
    val focus = LocalFocusManager.current
    var sheet by remember { mutableStateOf<ChatSheet>(ChatSheet.None) }
    val openHere = { id: String -> onOpenChat(ChatRef(ref.serverId, id)) }
    val rowActions = remember(chat, composer) { rowActions(composer, chat, actions, ref.chatId, { sheet = it }, openHere) }

    LaunchedEffect(chat.composerTick) {
        val reload = chat.artifacts.update(chat.rowList(), composer.state()?.running == true)

        if (reload) {
            chat.artifacts.reload { model.chatChangedFiles(ref) }
        }
    }

    DisposableEffect(chat) {
        chat.start()

        onDispose {
            composer.flushDraft()
            live?.release(ref.key)
            chat.close()
        }
    }

    ChatRecentsCover()
    ChatFrameProbe(probe)
    ChatFixture(fixture, chat, composer, listState)

    val speech = remember { SpeechReader(context) }

    DisposableEffect(speech) { onDispose { speech.shutdown() } }

    CompositionLocalProvider(LocalUriHandler provides ChatUriHandler(context, { sheet = ChatSheet.Files(ref.chatId, it) }, openHere)) {
        Column(Modifier.fillMaxSize().background(Design.colors.ground).imePadding()) {
            ChatTopBar(chat.header, onBack, showBack = showBack, onChanges = { sheet = ChatSheet.Diff(ref.chatId) }, onFiles = { sheet = ChatSheet.Files(ref.chatId) })

            chat.failure?.let { ZText(it, TextKind.Meta, Design.colors.failed, Modifier.padding(16.dp)) }

            Box(Modifier.weight(1f).pointerInput(Unit) { detectTapGestures { focus.clearFocus() } }) {
                ChatRowList(chat, actions, rowActions, listState, tail, Modifier.fillMaxSize(), statusShown = statusShown) {
                    ChatStatusLine(wait, chat.header)
                }
                ChatNewPill(
                    visible = !tail.following && tail.unseen > 0,
                    onClick = { scope.launch { listState.scrollToItem(0) } },
                    modifier = Modifier.align(Alignment.BottomCenter).padding(bottom = 12.dp),
                )
            }

            ChatArtifactsChip(chat.artifacts.list.count.toInt(), { sheet = ChatSheet.Artifacts })
            ComposerBar(chat, composer, actions) { sheet = it }
        }
    }

    CompositionLocalProvider(LocalSpeech provides speech) {
        ChatSheetHost(sheet, model, ref.serverId, chat, actions, { sheet = it }, { key ->
            sheet = ChatSheet.None
            scope.launch { jumpToRow(listState, displayKeys(chat, mode), key, statusShown) }
        }) { sheet = ChatSheet.None }
    }
}

/* reversed list: the status item sits at 0 */
fun rowIndex(display: List<String>, key: String, statusShown: Boolean): Int? =
    display.indexOf(key).takeIf { it >= 0 }?.let { it + if (statusShown) 1 else 0 }

private suspend fun jumpToRow(state: LazyListState, display: List<String>, key: String, statusShown: Boolean) {
    rowIndex(display, key, statusShown)?.let { state.animateScrollToItem(it) }
}

private fun rowActions(composer: ComposerModel, chat: ChatModel, actions: ChatActions, chatId: String, show: (ChatSheet) -> Unit, openChat: (String) -> Unit) = ChatRowActions(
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

@Composable
private fun ChatOpenFailed(error: Throwable, onBack: () -> Unit) {
    val text = (error as? CoreException)?.let(::userText) ?: "This chat could not be opened."

    Column(Modifier.fillMaxSize().background(Design.colors.ground)) {
        ChatTopBar(null, onBack)
        ZText(text, TextKind.Body, Design.colors.failed, Modifier.padding(20.dp))
    }
}

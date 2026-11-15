package local.markhor.mobile.chat

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.ask.AskApprovalSheet
import local.markhor.mobile.ask.AskQuestionSheet
import local.markhor.mobile.ask.Load
import local.markhor.mobile.ask.rememberLoad
import local.markhor.mobile.core.ToolDetail
import local.markhor.mobile.diff.DiffSheet
import local.markhor.mobile.files.FilesSheet
import local.markhor.mobile.servers.ChatRef
import local.markhor.mobile.speech.SpeechButton
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Haptic
import local.markhor.mobile.design.LocalHaptics
import local.markhor.mobile.design.SheetHeader
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZButton
import local.markhor.mobile.design.ZSheet
import local.markhor.mobile.design.ZText
import androidx.compose.foundation.horizontalScroll
import local.markhor.mobile.core.galleryItems
import local.markhor.mobile.core.galleryOpening

@Composable
fun ChatSheetHost(sheet: ChatSheet, model: MarkhorModel, serverId: String, chat: ChatModel, actions: ChatActions, show: (ChatSheet) -> Unit, jump: (String) -> Unit, onClose: () -> Unit) {
    val header = chat.header

    when (sheet) {
        ChatSheet.None -> Unit
        is ChatSheet.Stop -> ChatStopSheet(actions, sheet.runId, header?.title.orEmpty(), onClose)
        ChatSheet.Settings -> ChatSettingsSheet(model, serverId, chat, actions, onClose)
        is ChatSheet.Diff -> DiffSheet(model, ChatRef(serverId, sheet.chatId), onClose, sheet.path)
        ChatSheet.Tasks -> ChatTasksSheet(header, onClose)
        ChatSheet.Artifacts ->ChatArtifactsSheet(chat.artifacts, artifactActions(model, serverId, header?.conversationId, chat, actions, show, jump), onClose)
        is ChatSheet.Files -> FilesSheet(model, ChatRef(serverId, sheet.chatId), onClose, sheet.path)
        is ChatSheet.Tool -> ChatToolSheet(sheet.key, actions, onClose)
        is ChatSheet.Gallery -> ChatGallery(galleryOpening(galleryItems(chat.rowList(), actions.loadedGalleryKeys()), sheet.item), actions, onClose)
        is ChatSheet.Copy -> ChatCopySheet(sheet.text, sheet.speech, onClose)
        is ChatSheet.Approval -> AskApprovalSheet(model, ChatRef(serverId, sheet.chatId), header?.title ?: "Approval", header?.projectName, null, onClose)
        is ChatSheet.Question -> AskQuestionSheet(model, ChatRef(serverId, sheet.chatId), null, onClose)
    }
}

@Composable
private fun ChatStopSheet(actions: ChatActions, runId: String, title: String, onClose: () -> Unit) {
    val scope = rememberCoroutineScope()
    val haptics = LocalHaptics.current

    ZSheet(onClose) {
        SheetHeader("Stop this run?", title, onClose)

        Row(Modifier.padding(horizontal = 20.dp).padding(bottom = 20.dp).navigationBarsPadding(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            ZButton("Cancel", ButtonKind.Secondary, onClose, Modifier.weight(1f))
            ZButton("Stop", ButtonKind.Primary, {
                haptics.play(Haptic.Stop)
                scope.launch { actions.stop(runId); onClose() }
            }, Modifier.weight(1f))
        }
    }
}

@Composable
private fun ChatToolSheet(key: String, actions: ChatActions, onClose: () -> Unit) {
    val load by rememberLoad(key, { actions.toolDetail(key) }, ::failureMessage)
    val colors = Design.colors

    ZSheet(onClose) {
        SheetHeader((load as? Load.Ready<ToolDetail>)?.value?.name ?: "Tool", null, onClose)

        Column(Modifier.verticalScroll(rememberScrollState()).padding(horizontal = 20.dp).padding(bottom = 20.dp).navigationBarsPadding(), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            when (val state = load) {
                Load.Loading -> ZText("Loading…", TextKind.Body, colors.muted)
                is Load.Failed -> ZText(state.message, TextKind.Body, colors.failed)
                is Load.Ready -> ToolBody(state.value)
            }
        }
    }
}

@Composable
private fun ToolBody(detail: ToolDetail) {
    val colors = Design.colors

    ZText("Input", TextKind.MetaStrong, colors.muted)
    ZText(detail.input, TextKind.Mono, colors.text, Modifier.horizontalScroll(rememberScrollState()))

    ZText(if (detail.failed) "Output (failed)" else "Output", TextKind.MetaStrong, colors.muted)
    ZText(detail.output ?: "No output yet.", TextKind.Mono, if (detail.failed) colors.failed else colors.text, Modifier.horizontalScroll(rememberScrollState()))

    if (detail.truncated) ZText("Shortened. Open it on the Mac for the rest.", TextKind.Meta, colors.faint)
}

@Composable
private fun ChatCopySheet(text: String, speech: String?, onClose: () -> Unit) {
    val context = LocalContext.current

    ZSheet(onClose) {
        SheetHeader("Message", null, onClose)

        Column(Modifier.padding(horizontal = 20.dp).padding(bottom = 20.dp).navigationBarsPadding(), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            ZText(text, TextKind.Meta, Design.colors.muted, maxLines = 6)
            ZButton("Copy", ButtonKind.Primary, {
                (context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager).setPrimaryClip(ClipData.newPlainText("message", text))
                onClose()
            }, Modifier.fillMaxWidth())
            speech?.let { SpeechButton(it) }
        }
    }
}

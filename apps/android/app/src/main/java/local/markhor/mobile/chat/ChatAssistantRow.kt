package local.markhor.mobile.chat

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import local.markhor.mobile.core.RowBody
import local.markhor.mobile.speech.speechText

@OptIn(ExperimentalFoundationApi::class)
@Composable
fun ChatAssistantRow(body: RowBody.Assistant, actions: ChatRowActions) {
    RichBlocks(
        body.blocks,
        Modifier.fillMaxWidth().combinedClickable(onClick = {}, onLongClick = { actions.copyReply(plainText(body.blocks), speechText(body.blocks)) }),
    )
}

package local.markhor.mobile.chat

import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.ImageBitmap
import local.markhor.mobile.core.AttachmentView
import local.markhor.mobile.core.ChatRow
import local.markhor.mobile.core.RowBody
import local.markhor.mobile.core.SendResolution

class ChatRowActions(
    val tool: (String) -> Unit,
    val copy: (String) -> Unit,
    val copyReply: (String, String) -> Unit,
    val approval: (String) -> Unit,
    val question: (String) -> Unit,
    val resolve: (String, SendResolution) -> Unit,
    val openChat: (String) -> Unit,
    val updating: () -> Boolean,
    val reasoningOpen: (String) -> Boolean,
    val toggleReasoning: (String) -> Unit,
    val toolGroupOpen: (String) -> Boolean,
    val toggleToolGroup: (String) -> Unit,
    val thumbnail: suspend (String) -> ImageBitmap?,
    val openImage: (AttachmentView) -> Unit,
    val projectThumbnail: suspend (String) -> ImageBitmap?,
    val openProjectImage: (String, String) -> Unit,
    val openFile: (String) -> Unit,
)

@Composable
fun ChatRowView(row: ChatRow, actions: ChatRowActions) {
    when (val body = row.body) {
        is RowBody.User -> ChatUserRow(body, actions)
        is RowBody.Assistant -> ChatAssistantRow(body, actions)
        is RowBody.Reasoning -> ChatReasoningRow(row.key, body, actions)
        is RowBody.ToolGroup -> ChatToolGroupRow(row.key, body, actions)
        is RowBody.Approval -> ChatApprovalRow(body, actions)
        is RowBody.Question -> ChatQuestionRow(body, actions)
        is RowBody.RunEnd -> ChatRunEndRow(body)
        is RowBody.Notice -> ChatNoticeRow(body.text)
        is RowBody.Compaction -> ChatSeamRow(body.label, null)
        is RowBody.ForkSeam -> ChatSeamRow("Forked from ${body.sourceTitle}") { actions.openChat(body.sourceConversationId) }
        is RowBody.AgentSwitch -> ChatSeamRow(body.label, null)
        is RowBody.FileCard -> ChatFileCardRow(body, actions)
        is RowBody.NextStep -> ChatNoticeRow("Suggested next step: ${body.text}")
    }
}

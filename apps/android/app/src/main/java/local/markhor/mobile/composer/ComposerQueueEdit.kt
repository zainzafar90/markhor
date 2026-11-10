package local.markhor.mobile.composer

import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import local.markhor.mobile.core.QueuedMessage
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.SheetHeader
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZButton
import local.markhor.mobile.design.ZSheet
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.styleOf

/* edits a message still waiting in the queue */
@Composable
fun ComposerQueueEdit(message: QueuedMessage, onClose: () -> Unit, onSave: suspend (String, String) -> String?) {
    val colors = Design.colors
    var draft by rememberSaveable(message.commandId) { mutableStateOf(message.text) }
    var problem by remember { mutableStateOf<String?>(null) }
    var saving by remember { mutableStateOf(false) }
    val scope = rememberCoroutineScope()
    val shape = RoundedCornerShape(Design.radii.card.dp)

    ZSheet(onClose) {
        SheetHeader("Edit message", null, onClose)
        BasicTextField(
            value = draft,
            onValueChange = { draft = it },
            modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp).heightIn(min = 120.dp)
                .border(1.dp, colors.strongLine, shape).padding(14.dp)
                .semantics { contentDescription = "Queued message" },
            textStyle = styleOf(TextKind.Body, colors.text),
            cursorBrush = SolidColor(colors.text),
        )
        problem?.let { ZText(it, TextKind.Meta, colors.failed, Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 8.dp)) }
        Row(Modifier.fillMaxWidth().padding(20.dp), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            ZButton("Cancel", ButtonKind.Secondary, onClose, Modifier.weight(1f))
            ZButton("Save", ButtonKind.Primary, {
                saving = true
                scope.launch {
                    problem = onSave(message.commandId, draft)
                    saving = false

                    if (problem == null) onClose()
                }
            }, Modifier.weight(1f), enabled = draft.isNotBlank() && !saving)
        }
    }
}

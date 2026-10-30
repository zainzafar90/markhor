package local.markhor.mobile.chat

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.RowBody
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText

/* collapsed to one line; tap shows the whole thought */
@Composable
fun ChatReasoningRow(key: String, body: RowBody.Reasoning, actions: ChatRowActions) {
    val colors = Design.colors
    val open = actions.reasoningOpen(key)

    Column(
        Modifier.fillMaxWidth().clickable(role = Role.Button) { actions.toggleReasoning(key) }.padding(vertical = 2.dp),
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            ZIcon(Icon.ChevronRight, colors.faint, Modifier.graphicsLayer { rotationZ = if (open) 90f else 0f }, size = 14.dp)
            ZText(body.summary.ifBlank { "Thinking" }, TextKind.Meta, colors.muted, Modifier.weight(1f), maxLines = 1)
        }

        if (open) {
            ZText(body.text, TextKind.Meta, colors.muted, Modifier.padding(start = 20.dp))
        }
    }
}

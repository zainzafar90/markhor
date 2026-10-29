package local.zenro.mobile.chat

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.zenro.mobile.core.RowBody
import local.zenro.mobile.design.Design
import local.zenro.mobile.design.Icon
import local.zenro.mobile.design.TextKind
import local.zenro.mobile.design.ZIcon
import local.zenro.mobile.design.ZText

/* collapsed to one line; tap shows the whole thought */
@Composable
fun ChatReasoningRow(key: String, body: RowBody.Reasoning) {
    val colors = Design.colors
    var open by rememberSaveable(key) { mutableStateOf(false) }

    Column(
        Modifier.fillMaxWidth().clickable(role = Role.Button) { open = !open }.padding(vertical = 2.dp),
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

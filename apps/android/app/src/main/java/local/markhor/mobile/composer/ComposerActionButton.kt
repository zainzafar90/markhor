package local.markhor.mobile.composer

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.ZIcon

enum class ActionKind { Send, Stop }

/* primary is text on ground, never accent; faint when nothing can go */
@Composable
fun ComposerActionButton(kind: ActionKind, enabled: Boolean, onClick: () -> Unit) {
    val colors = Design.colors
    val live = enabled || kind == ActionKind.Stop

    Box(
        Modifier.size(40.dp).clip(CircleShape)
            .background(if (live) colors.text else colors.raised, CircleShape)
            .clickable(enabled = live, role = Role.Button, onClick = onClick)
            .semantics { contentDescription = if (kind == ActionKind.Stop) "Stop" else "Send" },
        contentAlignment = Alignment.Center,
    ) {
        ZIcon(if (kind == ActionKind.Stop) Icon.Stop else Icon.Send, if (live) colors.ground else colors.faint, size = if (kind == ActionKind.Stop) 16.dp else 20.dp)
    }
}

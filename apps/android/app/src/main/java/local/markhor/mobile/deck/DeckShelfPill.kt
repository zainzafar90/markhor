package local.markhor.mobile.deck

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.flatPanel

@Composable
fun DeckShelfPill(count: Int, open: Boolean, onToggle: () -> Unit) {
    val colors = Design.colors

    Row(
        Modifier
            .padding(top = 6.dp)
            .flatPanel(colors.panel, colors.line, 999.dp)
            .clip(CircleShape)
            .clickable(role = Role.Button, onClick = onToggle)
            .padding(horizontal = 14.dp, vertical = 9.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        ZIcon(Icon.Archive, colors.muted, size = 16.dp)
        ZText("Shelf · $count", TextKind.MetaStrong, colors.muted)
        ZIcon(if (open) Icon.ChevronDown else Icon.ChevronRight, colors.faint, size = 16.dp)
    }
}

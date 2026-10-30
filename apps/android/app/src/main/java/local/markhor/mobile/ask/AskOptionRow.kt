package local.markhor.mobile.ask

import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText

@Composable
fun AskOptionRow(label: String, description: String, selected: Boolean, multi: Boolean, onClick: () -> Unit) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.card.dp)
    val edge = if (selected) colors.text else colors.line

    Row(
        Modifier
            .fillMaxWidth()
            .defaultMinSize(minHeight = 52.dp)
            .background(colors.card, shape)
            .border(1.dp, edge, shape)
            .clip(shape)
            .clickable(role = if (multi) Role.Checkbox else Role.RadioButton, onClick = onClick)
            .semantics { this.selected = selected }
            .padding(horizontal = 14.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Marker(selected, multi)

        Column(Modifier.weight(1f)) {
            ZText(label, TextKind.Card, colors.text)

            if (description.isNotBlank()) {
                ZText(description, TextKind.Meta, colors.muted)
            }
        }
    }
}

@Composable
private fun Marker(selected: Boolean, multi: Boolean) {
    val colors = Design.colors
    val shape = if (multi) RoundedCornerShape(4.dp) else CircleShape

    Box(
        Modifier
            .size(20.dp)
            .background(if (selected) colors.text else colors.card, shape)
            .border(1.dp, if (selected) colors.text else colors.strongLine, shape),
        contentAlignment = Alignment.Center,
    ) {
        if (selected) {
            ZIcon(Icon.Check, colors.ground, size = 14.dp)
        }
    }
}

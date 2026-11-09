package local.markhor.mobile.newchat

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Haptic
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.LocalHaptics
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText

data class MenuRow(val label: String, val checked: Boolean, val onPick: () -> Unit)

data class MenuSection(val title: String?, val rows: List<MenuRow>)

/* Material supplies the popup; rows use our tokens */
@Composable
fun ChoiceMenu(description: String, sections: List<MenuSection>, modifier: Modifier = Modifier, label: @Composable RowScope.() -> Unit) {
    val colors = Design.colors
    val haptics = LocalHaptics.current
    var open by remember { mutableStateOf(false) }

    Box(modifier) {
        Row(
            Modifier.defaultMinSize(minHeight = 44.dp).clickable(role = Role.Button) { open = true }
                .semantics { contentDescription = description }.padding(horizontal = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            label()
            ZIcon(Icon.ChevronDown, colors.muted, size = 12.dp)
        }

        DropdownMenu(open, { open = false }, containerColor = colors.panel, shape = RoundedCornerShape(Design.radii.card.dp), tonalElevation = 0.dp) {
            sections.forEach { section ->
                section.title?.let { ZText(it, TextKind.MetaStrong, colors.muted, Modifier.padding(horizontal = 16.dp, vertical = 6.dp)) }

                section.rows.forEach { row ->
                    DropdownMenuItem(
                        text = { ZText(row.label, TextKind.Body, colors.text, maxLines = 1) },
                        trailingIcon = { if (row.checked) ZIcon(Icon.Check, colors.text, size = 18.dp) },
                        onClick = {
                            haptics.play(Haptic.Tick)
                            open = false
                            row.onPick()
                        },
                    )
                }
            }
        }
    }
}

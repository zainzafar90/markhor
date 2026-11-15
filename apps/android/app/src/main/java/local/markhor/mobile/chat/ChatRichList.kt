package local.markhor.mobile.chat

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.ListItem
import local.markhor.mobile.core.RichBlock
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText

@Composable
fun RichList(list: RichBlock.Bullets) {
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        list.items.forEachIndexed { index, item ->
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Marker(list, index, item)
                RichBlocks(item.blocks, Modifier.weight(1f))
            }
        }
    }
}

@Composable
private fun Marker(list: RichBlock.Bullets, index: Int, item: ListItem) {
    val colors = Design.colors
    val checked = item.checked

    when {
        checked != null -> TaskBox(checked)
        list.ordered -> ZText("${(list.start ?: 1uL).toLong() + index}.", TextKind.ChatBody, colors.muted, Modifier.widthIn(min = 20.dp))
        else -> ZText("•", TextKind.ChatBody, colors.muted, Modifier.widthIn(min = 20.dp))
    }
}

@Composable
private fun TaskBox(checked: Boolean) {
    val colors = Design.colors
    val shape = RoundedCornerShape(4.dp)

    Box(
        Modifier.padding(top = 4.dp).size(16.dp)
            .background(if (checked) colors.text else colors.panel, shape)
            .border(1.dp, colors.strongLine, shape),
        contentAlignment = Alignment.Center,
    ) {
        if (checked) {
            ZIcon(Icon.Check, colors.ground, size = 12.dp)
        }
    }
}

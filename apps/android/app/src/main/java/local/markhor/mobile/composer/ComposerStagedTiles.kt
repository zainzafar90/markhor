package local.markhor.mobile.composer

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText

private val Side = 64.dp

fun stagedLabel(item: Staged): String = when {
    item.failed -> "${item.name} (failed)"
    item.id == null -> "${item.name}, uploading"
    else -> item.name
}

/* every tile is one size so a finished upload moves nothing */
@Composable
fun StagedTiles(items: List<Staged>, remove: (Staged) -> Unit) {
    Row(Modifier.horizontalScroll(rememberScrollState()).padding(start = 12.dp, end = 12.dp, top = 12.dp, bottom = 4.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        items.forEach { StagedTile(it, remove) }
    }
}

@Composable
private fun StagedTile(item: Staged, remove: (Staged) -> Unit) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.chip.dp)

    Box(
        Modifier.size(Side).clip(shape).background(colors.panel, shape)
            .border(1.dp, if (item.failed) colors.failed else colors.line, shape)
            .clickable(role = Role.Button, onClickLabel = "Remove ${item.name}") { remove(item) }
            .semantics { contentDescription = stagedLabel(item) },
    ) {
        val preview = item.preview

        if (preview != null) {
            Image(preview, null, Modifier.fillMaxSize().alpha(if (item.id == null) 0.5f else 1f), contentScale = ContentScale.Crop)
        } else {
            ZText(item.name, TextKind.Caption, if (item.failed) colors.failed else colors.muted, Modifier.align(Alignment.Center).padding(6.dp), maxLines = 3)
        }

        Box(Modifier.align(Alignment.TopEnd).padding(3.dp).size(18.dp).background(colors.ground, shape), contentAlignment = Alignment.Center) {
            ZIcon(Icon.Close, colors.text, size = 12.dp)
        }
    }
}

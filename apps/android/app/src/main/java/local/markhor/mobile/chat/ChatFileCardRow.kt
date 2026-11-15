package local.markhor.mobile.chat

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.FileCardFile
import local.markhor.mobile.core.FileCardKind
import local.markhor.mobile.core.RowBody
import local.markhor.mobile.core.fileCardIsPage
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText

/* stands alone; survives a fold */
@Composable
fun ChatFileCardRow(body: RowBody.FileCard, actions: ChatRowActions) {
    Column(Modifier.fillMaxWidth().padding(vertical = 4.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        body.files.forEach { file ->
            when {
                fileCardIsPage(file) -> ChatPageCard(file)
                file.kind == FileCardKind.IMAGE -> FileTile(file, actions)
                else -> FileLine(file, actions)
            }
        }

        body.caption?.let { ZText(it, TextKind.Meta, Design.colors.muted) }
    }
}

@Composable
private fun FileTile(file: FileCardFile, actions: ChatRowActions) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.panel.dp)
    val image by produceState<ImageBitmap?>(null, file.path) {
        value = if (loadsAsImage(file)) actions.projectThumbnail(file.path) else null
    }

    Box(
        Modifier.size(TILE_WIDTH_DP.dp, TILE_HEIGHT_DP.dp).clip(shape).background(colors.panel).border(1.dp, colors.line, shape)
            .clickable(role = Role.Button, onClickLabel = "Open ${file.name}") { actions.openProjectImage(file.path, file.name) },
        Alignment.Center,
    ) {
        val loaded = image

        if (loaded != null) {
            Image(loaded, file.name, Modifier.fillMaxSize(), contentScale = ContentScale.Crop)
        } else {
            ZText(if (loadsAsImage(file)) file.name else "${file.name} is too large to show", TextKind.Meta, colors.faint, Modifier.padding(12.dp))
        }
    }
}

/* name and size; opens the file viewer */
@Composable
private fun FileLine(file: FileCardFile, actions: ChatRowActions) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.panel.dp)

    Row(
        Modifier.fillMaxWidth().defaultMinSize(minHeight = 44.dp).clip(shape).border(1.dp, colors.line, shape)
            .clickable(role = Role.Button, onClickLabel = "Open file ${file.name}") { actions.openFile(file.path) }
            .padding(horizontal = 12.dp, vertical = 12.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        ZIcon(Icon.Clipboard, colors.muted, size = 16.dp)
        ZText(file.name, TextKind.Body, colors.text, Modifier.weight(1f), maxLines = 1)
        ZText(fileSizeText(file.size), TextKind.Caption, colors.muted, maxLines = 1)
    }
}

package local.markhor.mobile.chat

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.ArtifactEntry
import local.markhor.mobile.core.ChangedEntry
import local.markhor.mobile.core.FileCardKind
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.IconTap
import local.markhor.mobile.design.SheetHeader
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZSheet
import local.markhor.mobile.design.ZText

class ArtifactActions(
    val thumbnail: suspend (String) -> ImageBitmap?,
    val open: (ArtifactEntry) -> Unit,
    val jump: (String) -> Unit,
    val openChanged: (ChangedEntry) -> Unit,
    val reload: suspend () -> Unit,
)

@Composable
fun ChatArtifactsSheet(state: ChatArtifactsState, actions: ArtifactActions, onClose: () -> Unit) {
    val list = state.list

    LaunchedEffect(Unit) { actions.reload() }

    ZSheet(onClose) {
        SheetHeader("Artifacts", null, onClose)

        LazyColumn(Modifier.fillMaxWidth().navigationBarsPadding().padding(start = 16.dp, end = 8.dp)) {
            if (list.changed.isNotEmpty() && list.shown.isNotEmpty()) {
                item { Heading("Shown") }
            }

            items(list.shown, key = { "s:" + it.path }) { ShownRow(it, actions) }

            if (list.changed.isNotEmpty()) {
                item { Heading("Changed") }
            }

            items(list.changed, key = { "c:" + it.path }) { ChangedRow(it, actions) }

            if (list.more > 0u) {
                item { ZText(moreChangedText(list.more), TextKind.Meta, Design.colors.muted, Modifier.padding(vertical = 10.dp)) }
            }
        }
    }
}

@Composable
private fun Heading(title: String) {
    ZText(title, TextKind.MetaStrong, Design.colors.muted, Modifier.padding(top = 14.dp, bottom = 4.dp))
}

@Composable
private fun ShownRow(entry: ArtifactEntry, actions: ArtifactActions) {
    val colors = Design.colors
    var failed by remember { mutableStateOf(false) }
    val gone = failed || goneByRule(entry)

    Row(Modifier.fillMaxWidth().defaultMinSize(minHeight = 60.dp), verticalAlignment = Alignment.CenterVertically) {
        Row(
            Modifier.weight(1f).clickable(enabled = !gone, role = Role.Button) { actions.open(entry) }.padding(vertical = 8.dp)
                .clearAndSetSemantics { contentDescription = artifactRowLabel(entry, gone) },
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            ArtifactThumb(entry, actions, gone) { failed = true }
            NameBlock(entry.name, artifactDetail(entry), Modifier.weight(1f))
            if (entry.page && !gone) Tag("Page", colors.accent)
            if (entry.edited && !gone) Tag("edited", colors.muted)
            ZText(if (gone) "not available" else fileSizeText(entry.size), TextKind.Meta, colors.muted, maxLines = 1)
        }

        JumpButton(entry.name, entry.from) { actions.jump(entry.rowKey) }
    }

    Rule()
}

@Composable
private fun ChangedRow(entry: ChangedEntry, actions: ArtifactActions) {
    val colors = Design.colors

    Row(Modifier.fillMaxWidth().defaultMinSize(minHeight = 60.dp), verticalAlignment = Alignment.CenterVertically) {
        Row(
            Modifier.weight(1f).clickable(role = Role.Button) { actions.openChanged(entry) }.padding(vertical = 8.dp)
                .clearAndSetSemantics { contentDescription = changedLabel(entry) },
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            ThumbBox { ZIcon(Icon.Clipboard, colors.faint, size = 18.dp) }
            NameBlock(entry.name, entry.folder.ifEmpty { null }, Modifier.weight(1f))
            Counts(entry)
        }

        val row = entry.rowKey

        if (row == null) Spacer(Modifier.size(44.dp)) else JumpButton(entry.name, entry.from) { actions.jump(row) }
    }

    Rule()
}

@Composable
private fun Counts(entry: ChangedEntry) {
    val colors = Design.colors

    if (entry.created) {
        ZText("new", TextKind.Meta, colors.muted)
        return
    }

    val added = entry.additions ?: return

    Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        ZText("+$added", TextKind.MonoMeta, colors.done)
        ZText("−${entry.deletions ?: 0u}", TextKind.MonoMeta, colors.failed)
    }
}

@Composable
private fun ArtifactThumb(entry: ArtifactEntry, actions: ArtifactActions, gone: Boolean, onFail: () -> Unit) {
    val image by produceState<ImageBitmap?>(null, entry.path) {
        if (entry.kind == FileCardKind.IMAGE && !gone) {
            value = actions.thumbnail(entry.path)

            if (value == null) onFail()
        }
    }

    ThumbBox {
        image?.let { Image(it, null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop) }
            ?: ZIcon(if (entry.page) Icon.Eye else Icon.Clipboard, Design.colors.faint, size = 18.dp)
    }
}

@Composable
private fun ThumbBox(content: @Composable () -> Unit) {
    val colors = Design.colors
    val shape = RoundedCornerShape(8.dp)

    Box(Modifier.size(44.dp).clip(shape).background(colors.panel).border(1.dp, colors.line, shape), Alignment.Center) { content() }
}

@Composable
private fun NameBlock(name: String, detail: String?, modifier: Modifier) {
    Column(modifier, verticalArrangement = Arrangement.spacedBy(2.dp)) {
        ZText(name, TextKind.Body, Design.colors.text, maxLines = 1)
        detail?.let { ZText(it, TextKind.Meta, Design.colors.muted, maxLines = 1) }
    }
}

@Composable
private fun Tag(text: String, tone: androidx.compose.ui.graphics.Color) {
    val shape = RoundedCornerShape(percent = 50)

    ZText(text, TextKind.Caption, tone, Modifier.border(1.dp, Design.colors.line, shape).padding(horizontal = 8.dp, vertical = 4.dp), maxLines = 1)
}

@Composable
private fun JumpButton(name: String, from: String?, onClick: () -> Unit) {
    IconTap(Icon.Send, "Jump to message with $name${jumpHint(from)?.let { ", $it" }.orEmpty()}", onClick)
}

@Composable
private fun Rule() {
    Spacer(Modifier.fillMaxWidth().height(1.dp).background(Design.colors.line))
}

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
fun Heading(title: String) {
    ZText(title, TextKind.MetaStrong, Design.colors.muted, Modifier.padding(top = 14.dp, bottom = 4.dp))
}


package local.markhor.mobile.composer

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntRect
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Popup
import androidx.compose.ui.window.PopupPositionProvider
import androidx.compose.ui.window.PopupProperties
import local.markhor.mobile.core.Suggestion
import local.markhor.mobile.core.Suggestions
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

private val ROW = 48.dp

/* sits on top of the bar so nothing below moves */
private object AboveAnchor : PopupPositionProvider {
    override fun calculatePosition(anchorBounds: IntRect, windowSize: IntSize, layoutDirection: LayoutDirection, popupContentSize: IntSize) =
        IntOffset(0, anchorBounds.top - popupContentSize.height)
}

@Composable
fun ComposerSuggestions(found: Suggestions?, onPick: (Suggestion) -> Unit) {
    if (found == null || (found.items.isEmpty() && found.note == null)) {
        return
    }

    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.card.dp)

    Popup(popupPositionProvider = AboveAnchor, properties = PopupProperties(focusable = false)) {
        Column(
            Modifier.fillMaxWidth().padding(horizontal = 12.dp).heightIn(max = ROW * 4 + 36.dp)
                .background(colors.panel, shape).border(1.dp, colors.strongLine, shape)
                .verticalScroll(rememberScrollState()),
        ) {
            found.items.forEach { SuggestionRow(it, onPick) }
            found.note?.let { ZText(it, TextKind.Meta, colors.muted, Modifier.padding(horizontal = 14.dp, vertical = 8.dp)) }
        }
    }
}

@Composable
private fun SuggestionRow(item: Suggestion, onPick: (Suggestion) -> Unit) {
    val colors = Design.colors
    val spoken = listOfNotNull(item.label, item.detail).joinToString(", ")

    Column(
        Modifier.fillMaxWidth().heightIn(min = ROW)
            .clickable(role = Role.Button) { onPick(item) }
            .semantics(mergeDescendants = true) { contentDescription = spoken }
            .padding(horizontal = 14.dp, vertical = 6.dp),
        verticalArrangement = androidx.compose.foundation.layout.Arrangement.Center,
    ) {
        ZText(item.label, TextKind.Mono, colors.text, maxLines = 1)
        item.detail?.let { ZText(it, TextKind.Meta, colors.muted, maxLines = 1) }
    }
}

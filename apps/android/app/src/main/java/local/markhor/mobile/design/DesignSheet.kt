package local.markhor.mobile.design

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp

/* Material 3 supplies the sheet mechanics only */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ZSheet(onDismiss: () -> Unit, content: @Composable ColumnScope.() -> Unit) {
    val colors = Design.colors
    val radius = Design.radii.panel.dp

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        shape = RoundedCornerShape(topStart = radius, topEnd = radius),
        containerColor = colors.panel,
        contentColor = colors.text,
        tonalElevation = 0.dp,
        scrimColor = Color.Black.copy(alpha = 0.5f),
        dragHandle = { SheetHandle() },
        content = content,
    )
}

@Composable
private fun SheetHandle() {
    Box(Modifier.fillMaxWidth().padding(top = 10.dp, bottom = 6.dp), contentAlignment = Alignment.Center) {
        Spacer(Modifier.width(36.dp).height(4.dp).background(Design.colors.strongLine, RoundedCornerShape(2.dp)))
    }
}

@Composable
fun SheetHeader(title: String, subtitle: String?, onClose: () -> Unit) {
    val colors = Design.colors

    Row(
        Modifier.fillMaxWidth().padding(start = 20.dp, end = 8.dp, top = 4.dp, bottom = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            ZText(title, TextKind.Title, colors.text, maxLines = 2)
            if (subtitle != null) {
                ZText(subtitle, TextKind.Meta, colors.muted, maxLines = 1)
            }
        }
        IconTap(Icon.Close, "Close", onClose)
    }
}

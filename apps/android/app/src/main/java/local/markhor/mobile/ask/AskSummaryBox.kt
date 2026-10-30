package local.markhor.mobile.ask

import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.flatPanel

/* the whole command, wrapped and never cut */
@Composable
fun AskSummaryBox(summary: String, scroll: ScrollState) {
    val colors = Design.colors

    ZText(
        text = summary,
        kind = TextKind.Mono,
        color = colors.text,
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(max = 280.dp)
            .flatPanel(colors.ground, colors.strongLine, Design.radii.button.dp)
            .verticalScroll(scroll)
            .padding(12.dp)
            .semantics { contentDescription = "Command: $summary" },
    )
}

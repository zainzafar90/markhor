package local.markhor.mobile.pair

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.PairPreview
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZButton
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.flatPanel

/* a link never claims alone; the host is confirmed first */
@Composable
fun PairConfirm(preview: PairPreview, flow: PairFlow, onPaired: () -> Unit) {
    val colors = Design.colors

    Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
        Column(
            Modifier.fillMaxWidth().flatPanel().padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            ZText("Pair this phone with ${preview.host}?", TextKind.BodyStrong, colors.text)
            ZText(preview.origin, TextKind.Mono, colors.muted)
        }

        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            ZButton("Cancel", ButtonKind.Secondary, flow::back, Modifier.weight(1f), enabled = !flow.busy)
            ZButton(
                if (flow.busy) "Pairing…" else "Pair",
                ButtonKind.Primary,
                { flow.claim(onPaired) },
                Modifier.weight(1f),
                enabled = !flow.busy,
            )
        }
    }
}

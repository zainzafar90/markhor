package local.markhor.mobile.pair

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZButton
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.styleOf

@Composable
fun PairEntry(flow: PairFlow, onPaste: () -> Unit, onScan: () -> Unit) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.card.dp)

    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        BasicTextField(
            value = flow.link,
            onValueChange = flow::edit,
            textStyle = styleOf(TextKind.Mono, colors.text),
            cursorBrush = SolidColor(colors.text),
            minLines = 3,
            maxLines = 6,
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri, imeAction = ImeAction.Done),
            modifier = Modifier
                .fillMaxWidth()
                .defaultMinSize(minHeight = 96.dp)
                .background(colors.card, shape)
                .border(1.dp, colors.strongLine, shape),
            decorationBox = { inner ->
                Box(Modifier.padding(14.dp)) {
                    if (flow.link.isEmpty()) {
                        ZText("https://…/#pair=… or markhor://pair?link=…", TextKind.Mono, colors.faint)
                    }

                    inner()
                }
            },
        )

        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            PasteButton(onPaste)
            ZButton("Scan QR code", ButtonKind.Secondary, onScan, Modifier.weight(1f))
        }

        ZButton("Continue", ButtonKind.Primary, flow::review, Modifier.fillMaxWidth(), enabled = flow.link.isNotEmpty())
    }
}

@Composable
private fun PasteButton(onPaste: () -> Unit) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.button.dp)

    Row(
        Modifier
            .defaultMinSize(minHeight = 48.dp)
            .background(colors.panel, shape)
            .border(1.dp, colors.strongLine, shape)
            .clip(shape)
            .clickable(role = Role.Button, onClick = onPaste)
            .padding(horizontal = 16.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        ZIcon(Icon.Clipboard, colors.text, size = 18.dp)
        ZText("Paste", TextKind.BodyStrong, colors.text)
    }
}

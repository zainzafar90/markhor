package local.markhor.mobile.app

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZButton
import local.markhor.mobile.design.ZText

/* two taps: unpair wipes this server's token and cache */
@Composable
fun UnpairRow(name: String, model: MarkhorModel, serverId: String, onRemoved: () -> Unit) {
    val colors = Design.colors
    var confirming by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }

    if (!confirming) {
        ZButton("Unpair", ButtonKind.Secondary, { confirming = true }, Modifier.padding(top = 4.dp))
        return
    }

    Column(Modifier.padding(top = 4.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        ZText("Unpair from $name?", TextKind.BodyStrong, colors.text)
        ZText("This removes this server's pairing and cached chats from this phone.", TextKind.Body, colors.muted)
        error?.let { ZText(it, TextKind.Meta, colors.failed) }

        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            ZButton("Cancel", ButtonKind.Secondary, { confirming = false }, Modifier.weight(1f))
            ZButton(
                "Unpair",
                ButtonKind.Primary,
                {
                    model.unpair(serverId).fold(
                        onSuccess = { onRemoved() },
                        onFailure = { error = "Could not clear secure storage." },
                    )
                },
                Modifier.weight(1f),
            )
        }
    }
}

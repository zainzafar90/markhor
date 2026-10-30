package local.markhor.mobile.app

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZButton
import local.markhor.mobile.design.ZText

/* two taps: unpair wipes the token and cache */
@Composable
fun UnpairRow(model: MarkhorModel, onClose: () -> Unit) {
    val colors = Design.colors
    var confirming by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }

    if (!confirming) {
        Row(
            Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp).clickable(role = Role.Button) { confirming = true }.padding(horizontal = 14.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            ZText("Unpair this phone", TextKind.Body, colors.failed)
        }
        return
    }

    Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        ZText("Unpair and delete the saved inbox from this phone?", TextKind.Body, colors.text)
        error?.let { ZText(it, TextKind.Meta, colors.failed) }

        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            ZButton("Cancel", ButtonKind.Secondary, { confirming = false }, Modifier.weight(1f))
            ZButton(
                "Unpair",
                ButtonKind.Primary,
                {
                    model.unpair().fold(
                        onSuccess = { onClose() },
                        onFailure = { error = "Could not clear secure storage." },
                    )
                },
                Modifier.weight(1f),
            )
        }
    }
}

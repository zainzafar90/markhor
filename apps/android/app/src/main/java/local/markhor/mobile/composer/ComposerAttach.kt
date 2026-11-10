package local.markhor.mobile.composer

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import local.markhor.mobile.chat.ChatActions
import local.markhor.mobile.design.Haptic
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.IconTap
import local.markhor.mobile.design.LocalHaptics
import local.markhor.mobile.design.SheetHeader
import local.markhor.mobile.design.ZButton
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.ZSheet
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.navigationBarsPadding

@Composable
fun ComposerAttachButton(model: ComposerModel, actions: ChatActions) = ComposerAttachButton(uploadTarget(model, actions))

@Composable
fun ComposerAttachButton(target: UploadTarget, enabled: Boolean = true) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val haptics = LocalHaptics.current
    var asking by remember { mutableStateOf(false) }
    val photo = rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { uri ->
        uri?.let { uploadUri(context, it, target, scope) }
    }
    val file = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        uri?.let { uploadUri(context, it, target, scope) }
    }

    IconTap(Icon.Plus, "Attach", { haptics.play(Haptic.Tick); asking = enabled })

    if (asking) {
        ZSheet({ asking = false }) {
            SheetHeader("Attach", null) { asking = false }

            Column(Modifier.padding(horizontal = 20.dp).padding(bottom = 20.dp).navigationBarsPadding(), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                ZButton("Photo", ButtonKind.Secondary, {
                    asking = false
                    photo.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
                }, Modifier.fillMaxWidth())
                ZButton("File", ButtonKind.Secondary, {
                    asking = false
                    file.launch(arrayOf("*/*"))
                }, Modifier.fillMaxWidth())
            }
        }
    }
}

private fun Modifier.fillMaxWidth(): Modifier = this.then(Modifier.fillMaxWidth())

@Composable
fun ComposerStagedRow(model: ComposerModel, actions: ChatActions) {
    val scope = rememberCoroutineScope()

    StagedChips(model.staged.toList()) { model.unstage(it, scope) }
}

@Composable
fun StagedChips(items: List<Staged>, remove: (Staged) -> Unit) {
    Row(Modifier.padding(horizontal = 12.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        items.forEach { item ->
            val label = when {
                item.failed -> "${item.name} (failed)"
                item.id == null -> "${item.name}…"
                else -> item.name
            }

            ComposerChip("$label  ✕", { remove(item) })
        }
    }
}

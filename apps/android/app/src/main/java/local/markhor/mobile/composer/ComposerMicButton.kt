package local.markhor.mobile.composer

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Haptic
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.LocalHaptics
import local.markhor.mobile.design.ZIcon

@Composable
fun ComposerMicButton(dictate: DictationControl) {
    val haptics = LocalHaptics.current
    val listening = dictate.listening

    Box(
        Modifier.size(48.dp).clip(CircleShape)
            .clickable(role = Role.Button) {
                haptics.play(Haptic.Tick)
                dictate.toggle()
            }
            .semantics { contentDescription = if (listening) "Stop dictation" else "Dictate" },
        contentAlignment = Alignment.Center,
    ) {
        ZIcon(Icon.Mic, if (listening) Design.colors.accent else Design.colors.muted)
    }
}

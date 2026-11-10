package local.markhor.mobile.composer

import android.Manifest
import android.content.pm.PackageManager
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.LifecycleOwner
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Haptic
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.LocalHaptics
import local.markhor.mobile.design.ZIcon

@Composable
fun ComposerMicButton(model: ComposerModel) {
    val context = LocalContext.current
    val haptics = LocalHaptics.current
    var listening by remember { mutableStateOf(false) }
    var split by remember { mutableStateOf("" to "") }
    val dictation = remember {
        ComposerDictation(
            context,
            { spoken ->
                val merged = mergeDictation(split.first, split.second, spoken)

                model.change(TextFieldValue(merged.text, TextRange(merged.caret)))
            },
            { message -> listening = false; model.error = message },
        )
    }
    val begin = {
        val sel = model.value.selection

        split = model.text.substring(0, sel.min) to model.text.substring(sel.max)
        listening = true
        model.error = null
        dictation.start()
    }
    val ask = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        if (granted) begin() else model.error = "Dictation is off. Turn on the microphone for Markhor in Settings."
    }

    DisposableEffect(dictation) {
        val owner = context as? LifecycleOwner
        val watch = LifecycleEventObserver { _, event -> if (event == Lifecycle.Event.ON_STOP) dictation.release() }

        owner?.lifecycle?.addObserver(watch)
        onDispose {
            owner?.lifecycle?.removeObserver(watch)
            dictation.release()
        }
    }

    Box(
        Modifier.size(48.dp).clip(CircleShape)
            .clickable(role = Role.Button) {
                haptics.play(Haptic.Tick)

                when {
                    listening -> dictation.finish()
                    ContextCompat.checkSelfPermission(context, Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED -> begin()
                    else -> ask.launch(Manifest.permission.RECORD_AUDIO)
                }
            }
            .semantics { contentDescription = if (listening) "Stop dictation" else "Dictate" },
        contentAlignment = Alignment.Center,
    ) {
        ZIcon(Icon.Mic, if (listening) Design.colors.accent else Design.colors.muted)
    }
}

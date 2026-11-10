package local.markhor.mobile.composer

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.TextFieldValue
import androidx.core.content.ContextCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.LifecycleOwner

/* Owned by ComposerBar so layout switches keep it. */
class DictationControl(private val context: Context, private val model: ComposerModel) {
    var listening by mutableStateOf(false)
        private set
    internal var askPermission: () -> Unit = {}
    private var split = "" to ""
    private val dictation = ComposerDictation(
        context,
        { spoken ->
            val merged = mergeDictation(split.first, split.second, spoken)

            model.change(TextFieldValue(merged.text, TextRange(merged.caret)))
        },
        { message -> listening = false; model.error = message },
    )

    fun toggle() {
        when {
            listening -> dictation.finish()
            ContextCompat.checkSelfPermission(context, Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED -> begin()
            else -> askPermission()
        }
    }

    /* typed edits and sends end dictation */
    fun stop() = dictation.release()

    internal fun answered(granted: Boolean) {
        if (granted) begin() else model.error = "Dictation is off. Turn on the microphone for Markhor in Settings."
    }

    private fun begin() {
        val sel = model.value.selection

        split = model.text.substring(0, sel.min) to model.text.substring(sel.max)
        listening = true
        model.error = null
        dictation.start()
    }
}

@Composable
fun rememberDictationControl(model: ComposerModel): DictationControl {
    val context = LocalContext.current
    val control = remember(model) { DictationControl(context, model) }
    val ask = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { control.answered(it) }

    control.askPermission = { ask.launch(Manifest.permission.RECORD_AUDIO) }

    DisposableEffect(control) {
        val owner = context as? LifecycleOwner
        val watch = LifecycleEventObserver { _, event -> if (event == Lifecycle.Event.ON_STOP) control.stop() }

        owner?.lifecycle?.addObserver(watch)
        onDispose {
            owner?.lifecycle?.removeObserver(watch)
            control.stop()
        }
    }

    return control
}

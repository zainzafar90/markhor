package local.zenro.mobile.pair

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import local.zenro.mobile.app.ZenroModel
import local.zenro.mobile.app.userText
import local.zenro.mobile.core.CoreException
import local.zenro.mobile.core.PairPreview

/* pair state: edit, confirm the host, then claim */
class PairFlow(private val model: ZenroModel, private val scope: CoroutineScope) {
    var link by mutableStateOf("")
        private set
    var preview by mutableStateOf<PairPreview?>(null)
        private set
    var error by mutableStateOf<String?>(null)
        private set
    var busy by mutableStateOf(false)
        private set

    fun edit(raw: String) {
        link = cleanLink(raw)
        preview = null
        error = null
    }

    fun review() {
        if (link.isEmpty()) {
            error = "Paste the pairing link first."
            return
        }

        try {
            preview = model.previewPair(link)
            error = null
        } catch (failure: CoreException) {
            preview = null
            error = userText(failure)
        }
    }

    fun back() {
        preview = null
    }

    fun claim(onDone: () -> Unit) {
        if (busy) {
            return
        }

        busy = true
        scope.launch {
            model.claimPair(link).fold(
                onSuccess = {
                    link = ""
                    preview = null
                    onDone()
                },
                onFailure = { error = (it as? CoreException)?.let(::userText) ?: "Pairing failed." },
            )
            busy = false
        }
    }
}

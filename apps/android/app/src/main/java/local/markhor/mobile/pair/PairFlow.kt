package local.markhor.mobile.pair

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.userText
import local.markhor.mobile.core.CoreException
import local.markhor.mobile.core.PairPreview

/* pair state: edit, confirm the host, then claim; the link never outlives that */
class PairFlow(private val model: MarkhorModel, private val scope: CoroutineScope) {
    var link by mutableStateOf("")
        private set
    var preview by mutableStateOf<PairPreview?>(null)
        private set
    var error by mutableStateOf<String?>(null)
        private set
    var busy by mutableStateOf(false)
        private set

    /* held only between a good preview and the claim */
    private var confirming = ""

    fun edit(raw: String) {
        link = cleanLink(raw)
        preview = null
        error = null
    }

    /* a deep link goes straight to the confirm step, never to a claim */
    fun open(raw: String) {
        edit(raw)
        review()
    }

    fun scanned(raw: String?) {
        val candidate = raw?.let(::usableScannedLink)

        if (candidate == null) {
            error = "That QR code does not contain a pairing link."
            return
        }

        open(candidate)
    }

    fun scannerUnavailable() {
        error = "Scanning needs Google Play services. Paste the link instead."
    }

    fun review() {
        val candidate = link

        if (candidate.isEmpty()) {
            error = "Paste the pairing link first."
            return
        }

        try {
            preview = model.previewPair(candidate)
            confirming = candidate
            error = null
        } catch (failure: CoreException) {
            preview = null
            error = userText(failure)
        }

        link = ""
    }

    fun back() {
        confirming = ""
        preview = null
    }

    fun claim(onDone: () -> Unit) {
        if (busy || confirming.isEmpty()) {
            return
        }

        busy = true
        scope.launch {
            val result = model.claimPair(confirming)

            confirming = ""
            result.fold(
                onSuccess = {
                    preview = null
                    onDone()
                },
                onFailure = {
                    preview = null
                    error = (it as? CoreException)?.let(::userText) ?: "Pairing failed."
                },
            )
            busy = false
        }
    }
}

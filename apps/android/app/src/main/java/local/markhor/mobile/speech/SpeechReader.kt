package local.markhor.mobile.speech

import android.content.Context
import android.speech.tts.TextToSpeech
import android.speech.tts.UtteranceProgressListener
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import java.util.Locale

val LocalSpeech = compositionLocalOf<SpeechReader?> { null }

private const val LAST = "markhor-last"
private const val PART = "markhor-part"

/* engine starts on first use; state from its callbacks */
class SpeechReader(private val context: Context) {
    var speaking by mutableStateOf<String?>(null)
        private set
    var failure by mutableStateOf<String?>(null)
        private set

    private var tts: TextToSpeech? = null
    private var ready = false
    private var pending: String? = null

    fun toggle(text: String) {
        val wasSpeaking = speaking == text

        stop()

        if (wasSpeaking) return

        failure = null

        if (ready) speak(text) else start(text)
    }

    fun stop() {
        pending = null
        speaking = null
        tts?.stop()
    }

    fun shutdown() {
        stop()
        tts?.shutdown()
        tts = null
        ready = false
    }

    private fun start(text: String) {
        pending = text
        speaking = text

        if (tts != null) return

        tts = TextToSpeech(context.applicationContext) { status -> onInit(status) }
    }

    private fun onInit(status: Int) {
        val engine = tts

        if (status != TextToSpeech.SUCCESS || engine == null) return fail("Read aloud is not available on this phone.")

        val language = engine.setLanguage(Locale.getDefault())

        if (language == TextToSpeech.LANG_MISSING_DATA || language == TextToSpeech.LANG_NOT_SUPPORTED) {
            return fail("No voice for this language is installed.")
        }

        engine.setOnUtteranceProgressListener(listener())
        ready = true
        pending?.let(::speak)
    }

    private fun speak(text: String) {
        val engine = tts ?: return fail("Read aloud is not available on this phone.")
        val chunks = speechChunks(text, TextToSpeech.getMaxSpeechInputLength() - 1)

        speaking = text
        chunks.forEachIndexed { i, chunk ->
            val result = engine.speak(chunk, TextToSpeech.QUEUE_ADD, null, if (i == chunks.lastIndex) LAST else PART)

            if (result != TextToSpeech.SUCCESS) return fail("Could not read this message.")
        }
    }

    private fun fail(message: String) {
        stop()
        failure = message
    }

    private fun listener() = object : UtteranceProgressListener() {
        override fun onStart(utteranceId: String?) = Unit

        override fun onDone(utteranceId: String?) {
            if (utteranceId == LAST) speaking = null
        }

        @Deprecated("engine callback")
        override fun onError(utteranceId: String?) {
            failure = "Could not read this message."
            speaking = null
        }
    }
}

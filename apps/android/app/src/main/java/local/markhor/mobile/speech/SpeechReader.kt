package local.markhor.mobile.speech

import android.content.Context
import android.os.Handler
import android.os.Looper
import android.speech.tts.TextToSpeech
import android.speech.tts.UtteranceProgressListener
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import java.util.Locale

val LocalSpeech = compositionLocalOf<SpeechReader?> { null }

/* engine starts on first use */
class SpeechReader(private val context: Context) {
    var speaking by mutableStateOf<String?>(null)
        private set
    var failure by mutableStateOf<String?>(null)
        private set

    private var tts: TextToSpeech? = null
    private var ready = false
    private var pending: String? = null
    private var read = 0
    private val main = Handler(Looper.getMainLooper())

    fun toggle(text: String) {
        val wasSpeaking = speaking == text

        stop()

        if (wasSpeaking) return

        failure = null

        if (ready) speak(text) else start(text)
    }

    fun stop() {
        read++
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

        var created: TextToSpeech? = null

        /* post: init may fire inside the constructor */
        created = TextToSpeech(context.applicationContext) { status -> main.post { onInit(created, status) } }
        tts = created
    }

    private fun onInit(engine: TextToSpeech?, status: Int) {
        if (engine == null || engine !== tts) return

        if (status != TextToSpeech.SUCCESS) return failInit("Read aloud is not available on this phone.")

        val language = engine.setLanguage(Locale.getDefault())

        if (language == TextToSpeech.LANG_MISSING_DATA || language == TextToSpeech.LANG_NOT_SUPPORTED) {
            return failInit("No voice for this language is installed.")
        }

        engine.setOnUtteranceProgressListener(listener())
        ready = true
        pending?.let(::speak)
    }

    private fun speak(text: String) {
        val engine = tts ?: return fail("Read aloud is not available on this phone.")
        val id = read
        val chunks = speechChunks(text, TextToSpeech.getMaxSpeechInputLength() - 1)

        speaking = text
        chunks.forEachIndexed { i, chunk ->
            val result = engine.speak(chunk, TextToSpeech.QUEUE_ADD, null, utteranceId(id, i == chunks.lastIndex))

            if (result != TextToSpeech.SUCCESS) return fail("Could not read this message.")
        }
    }

    private fun failInit(message: String) {
        tts?.shutdown()
        tts = null
        ready = false
        fail(message)
    }

    private fun fail(message: String) {
        stop()
        failure = message
    }

    private fun listener() = object : UtteranceProgressListener() {
        override fun onStart(utteranceId: String?) = Unit

        override fun onDone(utteranceId: String?) {
            main.post { if (isLastOfRead(utteranceId, read)) speaking = null }
        }

        @Deprecated("engine callback")
        override fun onError(utteranceId: String?) {
            main.post { if (isCurrentRead(utteranceId, read)) fail("Could not read this message.") }
        }
    }
}

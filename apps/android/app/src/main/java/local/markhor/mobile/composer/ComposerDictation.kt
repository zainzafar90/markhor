package local.markhor.mobile.composer

import android.content.Context
import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.speech.RecognitionListener
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer

fun dictationErrorText(code: Int, heard: Boolean): String? = when (code) {
    SpeechRecognizer.ERROR_INSUFFICIENT_PERMISSIONS -> "Dictation is off. Turn on the microphone for Markhor in Settings."
    SpeechRecognizer.ERROR_RECOGNIZER_BUSY -> "Dictation is busy. Try again in a moment."
    SpeechRecognizer.ERROR_AUDIO -> "Could not use the microphone. Check that no call or recording is using it."
    SpeechRecognizer.ERROR_NO_MATCH, SpeechRecognizer.ERROR_SPEECH_TIMEOUT -> if (heard) null else "Did not catch anything. Try again."
    SpeechRecognizer.ERROR_CLIENT -> null
    else -> "Dictation stopped. Tap the microphone to try again."
}

/* Main thread only. One recognizer, destroyed on every end. */
class ComposerDictation(
    private val context: Context,
    private val onText: (String) -> Unit,
    private val onEnd: (String?) -> Unit,
) {
    private var recognizer: SpeechRecognizer? = null
    private var heard = false
    val listening: Boolean get() = recognizer != null

    fun start() {
        val made = create() ?: return onEnd("Speech recognition is not available on this phone.")

        heard = false
        recognizer = made
        made.setRecognitionListener(listener)
        made.startListening(
            Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH)
                .putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
                .putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, true)
                .putExtra(RecognizerIntent.EXTRA_PREFER_OFFLINE, true),
        )
    }

    fun finish() {
        recognizer?.stopListening()
    }

    fun release(message: String? = null) {
        val old = recognizer ?: return

        recognizer = null
        old.cancel()
        old.destroy()
        onEnd(message)
    }

    private fun create(): SpeechRecognizer? = when {
        Build.VERSION.SDK_INT >= 33 && SpeechRecognizer.isOnDeviceRecognitionAvailable(context) ->
            SpeechRecognizer.createOnDeviceSpeechRecognizer(context)
        SpeechRecognizer.isRecognitionAvailable(context) -> SpeechRecognizer.createSpeechRecognizer(context)
        else -> null
    }

    private fun first(bundle: Bundle?): String? =
        bundle?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)?.firstOrNull()?.takeIf { it.isNotBlank() }

    private val listener = object : RecognitionListener {
        override fun onPartialResults(partialResults: Bundle?) {
            first(partialResults)?.let { heard = true; onText(it) }
        }

        override fun onResults(results: Bundle?) {
            first(results)?.let { heard = true; onText(it) }
            release()
        }

        override fun onError(error: Int) = release(dictationErrorText(error, heard))

        override fun onReadyForSpeech(params: Bundle?) = Unit
        override fun onBeginningOfSpeech() = Unit
        override fun onRmsChanged(rmsdB: Float) = Unit
        override fun onBufferReceived(buffer: ByteArray?) = Unit
        override fun onEndOfSpeech() = Unit
        override fun onEvent(eventType: Int, params: Bundle?) = Unit
    }
}

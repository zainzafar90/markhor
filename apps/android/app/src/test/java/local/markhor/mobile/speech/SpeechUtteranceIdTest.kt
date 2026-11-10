package local.markhor.mobile.speech

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class SpeechUtteranceIdTest {
    @Test
    fun olderReadCallbacksAreNotCurrent() {
        assertTrue(isLastOfRead(utteranceId(2, true), 2))
        assertTrue(isCurrentRead(utteranceId(2, false), 2))
        assertFalse(isLastOfRead(utteranceId(1, true), 2))
        assertFalse(isCurrentRead(utteranceId(1, false), 2))
        assertFalse(isCurrentRead(null, 2))
        assertFalse(isCurrentRead(utteranceId(12, false), 1))
    }
}

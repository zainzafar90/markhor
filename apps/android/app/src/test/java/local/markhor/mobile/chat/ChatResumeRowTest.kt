package local.markhor.mobile.chat

import java.time.ZoneId
import java.util.Locale
import local.markhor.mobile.core.ResumeArmed
import local.markhor.mobile.core.ResumeState
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ChatResumeRowTest {
    private fun state(armed: ResumeArmed?) = ResumeState(autoResume = true, offered = true, resetsAt = null, armed = armed)

    @Test
    fun nothingWaitingGivesNoNote() {
        assertNull(resumeNote(null, ZoneId.of("UTC"), Locale.US))
        assertNull(resumeNote(state(null), ZoneId.of("UTC"), Locale.US))
    }

    @Test
    fun aWaitingResumeNamesItsLocalTime() {
        val note = resumeNote(state(ResumeArmed("t1", "2026-11-11T10:01:00Z")), ZoneId.of("UTC"), Locale.US)

        assertEquals(true, note.orEmpty().startsWith("Resumes at ") && note.orEmpty().contains("10:01"))
    }

    @Test
    fun anUnreadableTimeStillSaysAResumeWaits() {
        assertEquals("Resume is waiting", resumeNote(state(ResumeArmed("t1", "soon")), ZoneId.of("UTC"), Locale.US))
    }

    @Test
    fun onlyAWaitingResumeCanBeCancelled() {
        assertNull(cancelableTask(null))
        assertNull(cancelableTask(state(null)))
        assertEquals("t1", cancelableTask(state(ResumeArmed("t1", "2026-11-11T10:01:00Z"))))
    }
}

package local.markhor.mobile.composer

import local.markhor.mobile.core.AttachmentView
import local.markhor.mobile.core.UploadPhase
import local.markhor.mobile.core.QueuedMessage
import local.markhor.mobile.core.SendState
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ComposerEditTest {
    private fun held(state: SendState, files: UInt) =
        QueuedMessage("c", "hello", files, state, false, emptyList(), null)

    @Test
    fun editIsOfferedForRefusedSendsWithOrWithoutFiles() {
        assertTrue(canEdit(held(SendState.REJECTED, 0u)))
        assertTrue(canEdit(held(SendState.REJECTED, 2u)))
        assertFalse(canEdit(held(SendState.FAILED, 0u)))
    }

    @Test
    fun editedFilesComeBackStagedWithTheirIds() {
        var next = 10L
        val files = listOf(
            AttachmentView("a", "one.png", "image/png", true, 5uL, UploadPhase.Ready),
            AttachmentView("b", "two.pdf", "application/pdf", false, 6uL, UploadPhase.Ready),
        )

        assertEquals(
            listOf(Staged(11, "one.png", "a"), Staged(12, "two.pdf", "b")),
            stagedAgain(files) { ++next },
        )
    }

    @Test
    fun heldTextJoinsTheCurrentDraft() {
        assertEquals("hello", editedText("", "hello"))
        assertEquals("now\nhello", editedText("now", "hello"))
    }
}

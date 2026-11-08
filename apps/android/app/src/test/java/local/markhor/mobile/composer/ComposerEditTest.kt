package local.markhor.mobile.composer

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
    fun editIsOfferedOnlyForRefusedSendsWithoutFiles() {
        assertTrue(canEdit(held(SendState.REJECTED, 0u)))
        assertFalse(canEdit(held(SendState.REJECTED, 2u)))
        assertFalse(canEdit(held(SendState.FAILED, 0u)))
    }

    @Test
    fun heldTextJoinsTheCurrentDraft() {
        assertEquals("hello", editedText("", "hello"))
        assertEquals("now\nhello", editedText("now", "hello"))
    }
}

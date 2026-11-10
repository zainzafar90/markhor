package local.markhor.mobile.newchat

import local.markhor.mobile.composer.Staged
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class NewChatFilesTest {
    @Test
    fun anUploadedFileCountsAsReadyAndSendsWithoutText() {
        val files = NewChatFiles()

        files.stage(Staged(1, "a.png", null))

        assertTrue(files.uploading)
        assertTrue(files.readyIds.isEmpty())
        assertNull(files.finish(1, Result.success("file-1")))
        assertFalse(files.uploading)
        assertEquals(listOf("file-1"), files.readyIds)
    }

    @Test
    fun aFailedUploadStopsWaitingAndReturnsItsProblem() {
        val files = NewChatFiles()

        files.stage(Staged(2, "b.pdf", null))

        assertNotNull(files.finish(2, Result.failure(IllegalStateException("no"))))
        assertFalse(files.uploading)
        assertTrue(files.readyIds.isEmpty())
        assertTrue(files.staged.single().failed)
    }

    @Test
    fun anUnknownLocalIdChangesNothing() {
        val files = NewChatFiles()

        assertNull(files.finish(9, Result.success("x")))
        assertTrue(files.staged.isEmpty())
    }

    @Test
    fun takingTheHomeClearsTheChipsSoAPlainSendIsFree() {
        val files = NewChatFiles()

        files.stage(Staged(1, "a.png", null))
        files.finish(1, Result.success("file-1"))
        files.home = "chat-1"

        assertEquals("chat-1", files.takeHome())
        assertTrue(files.readyIds.isEmpty())
        assertNull(files.takeHome())
    }
}

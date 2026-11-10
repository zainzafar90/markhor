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
        files.home = StagedHome(local.markhor.mobile.servers.ServerBinding("a", null), "chat-1")

        assertEquals(StagedHome(local.markhor.mobile.servers.ServerBinding("a", null), "chat-1"), files.takeHome())
        assertTrue(files.readyIds.isEmpty())
        assertNull(files.takeHome())
    }

    @Test
    fun takingTheHomeClosesTheFilesSoLateUploadsAreNotAttached() {
        val files = NewChatFiles()

        assertFalse(files.closed)
        files.takeHome()
        assertTrue(files.closed)
    }

    @Test
    fun aFailedSendReturnsItsFilesAsReadyChipsOnce() {
        val files = NewChatFiles()

        files.restore(listOf("f1", "f2"))
        files.restore(listOf("f1", "f2"))

        assertEquals(listOf("f1", "f2"), files.readyIds)
        assertEquals(2, files.staged.size)
    }

    @Test
    fun aChipRemovedWhileStartWaitedDoesNotComeBack() {
        val files = NewChatFiles()
        val chip = Staged(1, "a.png", "f1")

        files.stage(chip)
        files.remove(chip)
        files.restore(listOf("f1", "f2"))

        assertEquals(listOf("f2"), files.readyIds)
    }

    @Test
    fun aFailedSendKeepsAFileThatFinishedWhileItWaited() {
        val files = NewChatFiles()

        files.stage(Staged(1, "late.png", null))
        files.finish(1, Result.success("late"))
        files.restore(listOf("f1", "late"))

        assertEquals(listOf("late", "f1"), files.readyIds)
    }

    @Test
    fun aRestoredStartCarriesItsFilesToTheNextSend() {
        val state = NewChatState()

        state.loaded(emptyList(), local.markhor.mobile.servers.ServerBinding("mac", null), listOf(local.markhor.mobile.core.AgentOption(local.markhor.mobile.core.AgentKind.CLAUDE, true)))
        state.restore(StartInput("mac", null, local.markhor.mobile.core.AgentKind.CLAUDE, "", attachments = listOf("f1")))

        assertEquals(listOf("f1"), state.input()?.attachments)
    }

    @Test
    fun aResumedStartKeepsItsSavedFiles() {
        val starter = NewChatStarter(kotlinx.coroutines.CoroutineScope(kotlinx.coroutines.Dispatchers.Unconfined)) {}
        val saved = local.markhor.mobile.core.ResumedNewChat("c", "hi", "p", local.markhor.mobile.core.AgentKind.CLAUDE, listOf("f1"), null, null, null)

        resumeStart(starter, saved, "s") { kotlinx.coroutines.CompletableDeferred<Result<String>>().await() }

        assertEquals(listOf("f1"), starter.phase.value.input?.attachments)
    }

    @Test
    fun aNewChatUploadRunsInTheScopeThatOutlivesTheForm() {
        val form = kotlinx.coroutines.CoroutineScope(kotlinx.coroutines.Dispatchers.Unconfined)
        val sheet = kotlinx.coroutines.CoroutineScope(kotlinx.coroutines.Dispatchers.Unconfined)
        val plain = local.markhor.mobile.composer.UploadTarget({}, { _, _ -> }, { _, _, _, _ -> Result.success("") })
        val outliving = local.markhor.mobile.composer.UploadTarget({}, { _, _ -> }, { _, _, _, _ -> Result.success("") }, sheet)

        assertEquals(form, local.markhor.mobile.composer.uploadScope(plain, form))
        assertEquals(sheet, local.markhor.mobile.composer.uploadScope(outliving, form))
    }
}

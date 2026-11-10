package local.markhor.mobile.diff

import local.markhor.mobile.core.DiffFileState
import local.markhor.mobile.core.DiffFileView
import local.markhor.mobile.core.DiffLine
import local.markhor.mobile.core.DiffLineKind
import local.markhor.mobile.core.DiffPatchView
import local.markhor.mobile.core.DiffView
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class DiffTextTest {
    @Test
    fun aPathSplitsIntoNameAndFolder() {
        assertEquals("main.rs", fileName("src/app/main.rs"))
        assertEquals("src/app", folderOf("src/app/main.rs"))
        assertNull(folderOf("README.md"))
    }

    @Test
    fun binaryAndTooLargePatchesGetAClearNote() {
        assertEquals("Binary file. No preview.", patchNote(DiffPatchView.Binary))
        assertTrue(patchNote(DiffPatchView.TooLarge(300_000uL)).orEmpty().startsWith("Too large to show here"))
    }

    @Test
    fun aTextPatchHasNoNoteUnlessEmpty() {
        assertNull(patchNote(DiffPatchView.Text(listOf(DiffLine(DiffLineKind.ADD, "+x")))))
        assertNotNull(patchNote(DiffPatchView.Text(emptyList())))
    }

    @Test
    fun theSummaryCountsFilesAndFlagsTruncation() {
        val file = DiffFileView("a", null, DiffFileState.ADDED, 1u, 0u, DiffPatchView.Binary)

        assertEquals("1 file changed against main", diffSummary(DiffView(null, "main", false, listOf(file))))
        assertEquals("2 files changed against main. Showing the first part.", diffSummary(DiffView(null, "main", true, listOf(file, file))))
    }

    @Test
    fun sizesReadInTheRightUnit() {
        assertEquals("512 B", sizeText(512uL))
        assertEquals("256 KB", sizeText(262_144uL))
        assertEquals("2.0 MB", sizeText(2_097_152uL))
    }
}

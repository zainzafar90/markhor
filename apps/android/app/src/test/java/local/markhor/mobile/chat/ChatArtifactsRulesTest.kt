package local.markhor.mobile.chat

import local.markhor.mobile.core.ArtifactEntry
import local.markhor.mobile.core.ArtifactList
import local.markhor.mobile.core.ChangedEntry
import local.markhor.mobile.core.ChatRow
import local.markhor.mobile.core.FileCardFile
import local.markhor.mobile.core.FileCardKind
import local.markhor.mobile.core.RowBody
import local.markhor.mobile.core.StepImages
import local.markhor.mobile.core.ToolLine
import local.markhor.mobile.core.ToolStatus
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ChatArtifactsRulesTest {
    private fun entry(kind: FileCardKind = FileCardKind.FILE, size: ULong = 10uL, page: Boolean = false, edited: Boolean = false, caption: String? = null) =
        ArtifactEntry("out/a.png", "a.png", "out", kind, size, page, edited, caption, null, "r1")

    @Test
    fun chipReadsCountAndSpeaksItems() {
        assertEquals("Artifacts · 3", chipTitle(3))
        assertEquals("Artifacts, 1 item", chipLabel(1))
        assertEquals("Artifacts, 2 items", chipLabel(2))
    }

    @Test
    fun detailPrefersTheCaptionThenTheFolder() {
        assertEquals("shot", artifactDetail(entry(caption = "shot")))
        assertEquals("out", artifactDetail(entry()))
        assertNull(artifactDetail(entry().copy(folder = "")))
    }

    @Test
    fun rowLabelNamesKindEditedCaptionAndGone() {
        val label = artifactRowLabel(entry(FileCardKind.IMAGE, edited = true, caption = "hero"), gone = true)

        assertEquals("a.png, image, edited, hero, not available", label)
        assertEquals("a.png, page", artifactRowLabel(entry(page = true), gone = false))
    }

    @Test
    fun anImageOverTheCapIsGone() {
        assertTrue(goneByRule(entry(FileCardKind.IMAGE, MAX_IMAGE_BYTES + 1uL)))
        assertFalse(goneByRule(entry(FileCardKind.IMAGE, MAX_IMAGE_BYTES)))
        assertFalse(goneByRule(entry(FileCardKind.FILE, MAX_IMAGE_BYTES + 1uL)))
    }

    @Test
    fun changedLabelsCountOnlyEdits() {
        val edited = ChangedEntry("a", "a.rs", "", false, 3u, null, "r", null)

        assertEquals("a.rs, edited, 3 added, 0 removed", changedLabel(edited))
        assertEquals("a.rs, created", changedLabel(edited.copy(created = true)))
        assertEquals("1 more changed file in Changes", moreChangedText(1u))
        assertEquals("4 more changed files in Changes", moreChangedText(4u))
        assertEquals("From: fix it", jumpHint("fix it"))
    }

    @Test
    fun sizesUseDecimalUnits() {
        assertEquals("12 bytes", fileSizeText(12uL))
        assertEquals("2 KB", fileSizeText(2_000uL))
        assertEquals("1.5 MB", fileSizeText(1_500_000uL))
    }

    @Test
    fun theStateReadsTheDiffOnlyWhenIdleAndEdited() {
        val tool = ToolLine("t", "Edit", "a", ToolStatus.DONE, true, StepImages(emptyList(), 0u), listOf("a.rs"))
        val group = ChatRow("g", 1uL, RowBody.ToolGroup("1 step", listOf(tool), false, StepImages(emptyList(), 0u)))
        val card = ChatRow("c", 1uL, RowBody.FileCard(listOf(FileCardFile("a", "a", 1uL, FileCardKind.FILE)), null))
        val note = ChatRow("n", 1uL, RowBody.Notice("x"))
        val state = ChatArtifactsState { _, _ -> ArtifactList(emptyList(), emptyList(), 2u, 0u) }

        assertTrue(state.update(listOf(group, card, note), running = false))
        assertFalse(state.update(listOf(group, card, note), running = true))
        assertEquals(2u, state.list.count)
        assertEquals(listOf("g", "c"), artifactRows(listOf(group, card, note)).map { it.key })
        assertEquals(1, editCount(listOf(group)))
    }

    @Test
    fun jumpIndexSkipsTheStatusItem() {
        assertEquals(3, rowIndex(listOf("a", "b", "c"), "c", statusShown = true))
        assertEquals(2, rowIndex(listOf("a", "b", "c"), "c", statusShown = false))
        assertNull(rowIndex(listOf("a"), "z", statusShown = true))
    }
}

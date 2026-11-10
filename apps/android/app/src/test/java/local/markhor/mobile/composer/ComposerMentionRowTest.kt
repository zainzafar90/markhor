package local.markhor.mobile.composer

import org.junit.Test
import org.junit.Assert.assertEquals
import local.markhor.mobile.core.MentionChip

class ComposerMentionRowTest {
    @Test
    fun foldersKeepTheirSlash() {
        assertEquals("docs/  ✕", mentionLabel(MentionChip("docs/", "docs", true)))
        assertEquals("a.rs  ✕", mentionLabel(MentionChip("src/a.rs", "a.rs", false)))
    }
}

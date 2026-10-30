package local.markhor.mobile.composer

import local.markhor.mobile.core.AgentKind
import org.junit.Assert.assertEquals
import org.junit.Test

class ComposerLabelsTest {
    @Test
    fun rawDefaultWordNeverShows() {
        assertEquals("Claude", chipLabel("default", AgentKind.CLAUDE))
        assertEquals("Claude", chipLabel("", AgentKind.CLAUDE))
        assertEquals("Claude Opus 5.5", chipLabel("Claude Opus 5.5", AgentKind.CLAUDE))
    }

    @Test
    fun effortIdsShowAsWords() {
        assertEquals("Low", effortLabel("low"))
        assertEquals("Medium", effortLabel("medium"))
        assertEquals("High", effortLabel("high"))
        assertEquals("Default", effortLabel("default"))
    }

    @Test
    fun defaultEffortShowsTheModelsOwn() {
        assertEquals("Medium", shownEffort("default", "medium"))
        assertEquals("High", shownEffort("high", "medium"))
        assertEquals("Default", shownEffort("default", null))
    }
}

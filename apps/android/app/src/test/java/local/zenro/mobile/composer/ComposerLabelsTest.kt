package local.zenro.mobile.composer

import local.zenro.mobile.core.AgentKind
import local.zenro.mobile.core.ModelOption
import local.zenro.mobile.core.ModelsView
import org.junit.Assert.assertEquals
import org.junit.Test

class ComposerLabelsTest {
    private fun view(vararg options: ModelOption) = ModelsView(AgentKind.CLAUDE, options.toList(), null)

    @Test
    fun defaultModelShowsItsOwnLabel() {
        val models = view(ModelOption("default", "Sonnet 4.5", true, emptyList()))

        assertEquals("Sonnet 4.5", modelLabel("default", models, AgentKind.CLAUDE))
    }

    @Test
    fun rawDefaultWordNeverShows() {
        assertEquals("Claude", modelLabel("default", null, AgentKind.CLAUDE))
        assertEquals("Claude", modelLabel("", view(ModelOption("default", "Default", true, emptyList())), AgentKind.CLAUDE))
        assertEquals("Default", effortLabel("default"))
    }

    @Test
    fun namedModelUsesLabelOrId() {
        assertEquals("Opus", modelLabel("opus", view(ModelOption("opus", "Opus", false, emptyList())), AgentKind.CLAUDE))
        assertEquals("opus", modelLabel("opus", null, AgentKind.CLAUDE))
        assertEquals("High", effortLabel("high"))
    }
}

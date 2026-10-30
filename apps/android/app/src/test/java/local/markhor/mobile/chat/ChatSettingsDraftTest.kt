package local.markhor.mobile.chat

import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.core.ChatSettingsView
import local.markhor.mobile.core.ModelOption
import local.markhor.mobile.core.PermissionKind
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ChatSettingsDraftTest {
    private val view = ChatSettingsView(AgentKind.CLAUDE, "default", "Opus", "default", PermissionKind.ASK, emptyList(), false, 1uL, true)

    @Test
    fun unchangedDraftSendsNothing() {
        assertNull(changeOf(view, draftOf(view)))
    }

    @Test
    fun onlyChangedFieldsGo() {
        val change = changeOf(view, draftOf(view).copy(model = "opus", plan = true))

        assertEquals("opus", change?.model)
        assertEquals(true, change?.plan)
        assertNull(change?.effort)
        assertNull(change?.permission)
    }

    @Test
    fun defaultModelIsSelectedWhenSettingIsDefaultWord() {
        val option = ModelOption("opus-5", "Opus", true, emptyList(), null)

        assertTrue(isSelected(option, "default"))
        assertTrue(isSelected(option, ""))
        assertFalse(isSelected(ModelOption("x", "X", false, emptyList(), null), "default"))
    }

    @Test
    fun searchFiltersByLabel() {
        val models = listOf(ModelOption("a", "Claude Opus", false, emptyList(), null), ModelOption("b", "Haiku", false, emptyList(), null))

        assertEquals(listOf("b"), visibleModels(models, " hai ").map { it.id })
        assertEquals(2, visibleModels(models, "").size)
    }
}

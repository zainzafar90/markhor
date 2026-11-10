package local.markhor.mobile.chat

import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.core.ChatSettingsView
import local.markhor.mobile.core.PermissionKind
import local.markhor.mobile.core.PermissionOption
import org.junit.Assert.assertEquals
import org.junit.Test

class ChatInspectorRowsTest {
    private val ask = PermissionOption(PermissionKind.ASK, "Ask first", "Asks before edits")
    private val view = ChatSettingsView(AgentKind.CLAUDE, null, "default", "Opus", "high", PermissionKind.ASK, listOf(ask), true, null, null, 1uL, true)

    @Test
    fun rowsNameSettingsWithoutHeader() {
        val rows = inspectorRows(null, view).toMap()

        assertEquals("Claude", rows["Agent"])
        assertEquals("High", rows["Effort"])
        assertEquals("Ask first", rows["Permission"])
        assertEquals("On", rows["Plan mode"])
        assertEquals(null, rows["Context used"])
    }

    @Test
    fun unknownPermissionRowIsDropped() {
        assertEquals(null, inspectorRows(null, view.copy(permissionOptions = emptyList())).toMap()["Permission"])
    }
}

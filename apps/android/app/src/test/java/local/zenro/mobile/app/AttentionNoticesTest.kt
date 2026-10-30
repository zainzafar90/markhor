package local.zenro.mobile.app

import org.junit.Test
import local.zenro.mobile.core.AttentionAlert
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue

class AttentionNoticesTest {
    @Test
    fun noticeCarriesAStatusWordAndNeverMessageText() {
        assertEquals("Failed", noticeText(AttentionAlert("1", "Fix sync", true)))
        assertEquals("Needs you", noticeText(AttentionAlert("1", "Fix sync", false)))
    }

    @Test
    fun tapOpensTheChatLink() {
        assertEquals("zenro://chat/abc", noticeLink("abc"))
    }

    @Test
    fun permissionIsOwedOnlyOnceAfterLeavingWhileRunning() {
        assertTrue(permissionOwed(leftWhileRunning = true, asked = false))
        assertFalse(permissionOwed(leftWhileRunning = true, asked = true))
        assertFalse(permissionOwed(leftWhileRunning = false, asked = false))
    }
}

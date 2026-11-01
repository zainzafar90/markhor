package local.markhor.mobile.newchat

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class NewChatFolderPathsTest {
    @Test
    fun homeIsTheEmptyPath() {
        assertEquals("Home", folderTitle(null))
        assertEquals("Home", folderTitle(""))
        assertFalse(canGoUp(""))
        assertFalse(canGoUp(null))
    }

    @Test
    fun aFolderTitleIsItsLastName() {
        assertEquals("api", folderTitle("work/api"))
        assertEquals("work", folderTitle("work"))
        assertTrue(canGoUp("work"))
    }

    @Test
    fun goingUpDropsTheLastName() {
        assertEquals("work", parentPath("work/api"))
        assertEquals("", parentPath("work"))
        assertEquals("", parentPath(""))
    }

    @Test
    fun goingDownAddsAName() {
        assertEquals("work", childPath("", "work"))
        assertEquals("work/api", childPath("work", "api"))
    }

    @Test
    fun homeItselfCannotBeUsedAsAProject() {
        assertFalse(canUseFolder("", opening = false, loading = false))
        assertFalse(canUseFolder("work", opening = true, loading = false))
        assertFalse(canUseFolder("work", opening = false, loading = true))
        assertTrue(canUseFolder("work", opening = false, loading = false))
    }
}

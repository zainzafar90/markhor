package local.markhor.mobile.design

import androidx.compose.ui.graphics.Color
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Test

class DesignDiffColoursTest {
    private val theme = Color(0xFF123456)

    @Test
    fun standardKeepsThemeColours() {
        assertEquals(theme, diffAdd(DiffColours.Standard, theme))
        assertEquals(theme, diffRemove(DiffColours.Standard, theme))
    }

    @Test
    fun blueOrangeOverridesBothSides() {
        assertNotEquals(theme, diffAdd(DiffColours.BlueOrange, theme))
        assertNotEquals(diffAdd(DiffColours.BlueOrange, theme), diffRemove(DiffColours.BlueOrange, theme))
    }
}

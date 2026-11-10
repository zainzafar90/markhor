package local.markhor.mobile.design

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class DesignDiffColoursTest {
    private val dark = DesignColors(R4.night)
    private val light = DesignColors(R4.paper)
    private val lightGrounds = listOf(R4.paper, R4.latte, R4.tokyoDay, R4.githubLight).map { it.ground }

    @Test
    fun standardKeepsThemeColours() {
        assertEquals(dark.done, diffAdd(DiffColours.Standard, dark))
        assertEquals(dark.failed, diffRemove(DiffColours.Standard, dark))
    }

    @Test
    fun blueOrangeOverridesBothSides() {
        assertNotEquals(dark.done, diffAdd(DiffColours.BlueOrange, dark))
        assertNotEquals(diffAdd(DiffColours.BlueOrange, dark), diffRemove(DiffColours.BlueOrange, dark))
    }

    @Test
    fun lightThemesUseDarkerVariants() {
        assertNotEquals(diffAdd(DiffColours.BlueOrange, dark), diffAdd(DiffColours.BlueOrange, light))
        assertNotEquals(diffRemove(DiffColours.BlueOrange, dark), diffRemove(DiffColours.BlueOrange, light))
    }

    @Test
    fun lightVariantsReadOnEveryLightTheme() {
        val mode = DiffColours.BlueOrange

        lightGrounds.forEach { ground ->
            assertTrue(tintContrast(mode.addLightArgb!! and 0xFFFFFF, ground) >= 4.5)
            assertTrue(tintContrast(mode.removeLightArgb!! and 0xFFFFFF, ground) >= 4.5)
        }
    }

    @Test
    fun oldValuesFailOnPaper() {
        assertTrue(tintContrast(0x4C8DFF, R4.paper.ground) < 4.5)
    }
}

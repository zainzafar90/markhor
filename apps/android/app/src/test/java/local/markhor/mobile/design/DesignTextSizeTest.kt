package local.markhor.mobile.design

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class DesignTextSizeTest {
    @Test
    fun standardKeepsTheSystemScale() {
        assertEquals(1.3f, scaledFont(1.3f, TextSize.Standard), 0.0001f)
    }

    @Test
    fun theChoiceMultipliesTheSystemScale() {
        assertEquals(1.5f * 1.15f, scaledFont(1.5f, TextSize.Large), 0.0001f)
    }

    @Test
    fun everyThemeHasADistinctPalette() {
        val palettes = ThemeChoice.entries.filter { it != ThemeChoice.System }.map { paletteFor(it, false) }

        assertEquals(palettes.size, palettes.toSet().size)
        assertTrue(isLight(paletteFor(ThemeChoice.Latte, true)))
        assertTrue(!isLight(paletteFor(ThemeChoice.Dracula, false)))
    }
}

package local.markhor.mobile.composer

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ComposerImageShrinkTest {
    private val over = SHRINK_OVER_BYTES + 1

    @Test
    fun onlyImagesOverFiveMiBShrinkAndGifsNever() {
        assertTrue(needsShrink("image/jpeg", over))
        assertTrue(needsShrink("image/png", over))
        assertFalse(needsShrink("image/jpeg", SHRINK_OVER_BYTES))
        assertFalse(needsShrink("image/gif", over))
        assertFalse(needsShrink("application/pdf", over))
    }

    @Test
    fun theLongestEdgeFitsTwoThousandPixels() {
        assertEquals(2000 to 1000, fitEdge(4000, 2000, 2000, 1f))
        assertEquals(1000 to 2000, fitEdge(2000, 4000, 2000, 1f))
        assertEquals(1500 to 750, fitEdge(4000, 2000, 2000, 0.75f))
        assertEquals(800 to 600, fitEdge(800, 600, 2000, 1f))
    }

    @Test
    fun exifOrientationBecomesRotationAndMirror() {
        assertEquals(ExifTurn(0, false), exifTurn(1))
        assertEquals(ExifTurn(0, true), exifTurn(2))
        assertEquals(ExifTurn(180, false), exifTurn(3))
        assertEquals(ExifTurn(180, true), exifTurn(4))
        assertEquals(ExifTurn(90, true), exifTurn(5))
        assertEquals(ExifTurn(90, false), exifTurn(6))
        assertEquals(ExifTurn(270, true), exifTurn(7))
        assertEquals(ExifTurn(270, false), exifTurn(8))
        assertEquals(ExifTurn(0, false), exifTurn(0))
    }
}

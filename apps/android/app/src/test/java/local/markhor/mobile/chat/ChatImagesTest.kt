package local.markhor.mobile.chat

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.unit.IntSize
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

class ChatImagesTest {
    @Test
    fun theCacheDropsTheLeastRecentlyUsedOverBudget() {
        val cache = BoundedCache<String>(10) { it.length.toLong() }

        cache.put("a", "12345")
        cache.put("b", "12345")
        cache.get("a")
        cache.put("c", "12345")

        assertNotNull(cache.get("a"))
        assertNull(cache.get("b"))
        assertNotNull(cache.get("c"))
    }

    @Test
    fun theNewestEntryStaysEvenWhenItAloneIsOverBudget() {
        val cache = BoundedCache<String>(3) { it.length.toLong() }

        cache.put("big", "123456")

        assertNotNull(cache.get("big"))
    }

    @Test
    fun theSampleKeepsTheLongestEdgeAtOrOverTheLimit() {
        assertEquals(1, sampleSizeFor(2000, 1000, 2400))
        assertEquals(2, sampleSizeFor(4800, 2000, 2400))
        assertEquals(4, sampleSizeFor(12000, 9000, 2400))
    }

    @Test
    fun aZoomedImageStopsPanningAtItsEdge() {
        val size = IntSize(1000, 500)

        assertEquals(Offset(500f, 250f), clampPan(Offset(900f, 900f), 2f, size, size))
        assertEquals(Offset.Zero, clampPan(Offset(90f, 90f), 1f, size, size))
    }

    @Test
    fun aLetterboxedPhotoPansOnlyAcrossItsOwnPixels() {
        val wide = IntSize(2000, 1000)

        assertEquals(Offset(500f, 0f), clampPan(Offset(900f, 900f), 2f, IntSize(1000, 2000), wide))
    }

    @Test
    fun aFullCacheDirGivesAFailureNotACrash() {
        assertTrue(createViewFile(File("/no/such/cache/dir")).isFailure)
    }

    @Test
    fun aHugeThumbnailIsSampledDownBeforeItIsDecoded() {
        val sample = thumbnailSampleSize(60000, 60000)

        assertTrue((60000L / sample) * (60000L / sample) <= 4L * THUMBNAIL_EDGE * THUMBNAIL_EDGE)
    }
}

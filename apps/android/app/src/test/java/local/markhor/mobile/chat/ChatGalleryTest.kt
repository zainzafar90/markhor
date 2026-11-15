package local.markhor.mobile.chat

import local.markhor.mobile.core.UploadPhase
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ChatGalleryTest {
    @Test
    fun countReadsOneBasedOfTotal() {
        assertEquals("3 / 12", galleryCountText(2, 12))
    }

    @Test
    fun oneFingerAtFitScaleIsLeftToThePager() {
        assertFalse(takesGesture(1f, 1))
        assertTrue(takesGesture(1f, 2))
        assertTrue(takesGesture(2f, 1))
    }

    @Test
    fun cachedKeysAreListedForTheGallery() {
        val cache = BoundedCache<String>(100) { 1 }

        cache.put("a", "x")
        cache.put("b", "y")

        assertEquals(setOf("a", "b"), cache.keys())
    }

    @Test
    fun uploadFractionFollowsBytesSent() {
        assertEquals(0.5f, uploadFraction(UploadPhase.Uploading(5uL, 10uL))!!, 0.001f)
        assertNull(uploadFraction(UploadPhase.Uploading(0uL, 0uL)))
        assertNull(uploadFraction(UploadPhase.Failed("no")))
        assertEquals(1f, uploadFraction(UploadPhase.Ready)!!, 0.001f)
    }
}

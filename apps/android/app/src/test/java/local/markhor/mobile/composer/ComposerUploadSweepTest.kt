package local.markhor.mobile.composer

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class ComposerUploadSweepTest {
    @get:Rule
    val folder = TemporaryFolder()

    @Test
    fun removesOnlyLeftoverUploadCopies() {
        val dir = folder.root

        File(dir, "upload123.bin").writeText("a")
        File(dir, "upload9.bin").writeText("b")
        File(dir, "image_cache.bin").writeText("keep")
        File(dir, "upload.txt").writeText("keep")

        sweepUploadTemps(dir)

        assertEquals(listOf("image_cache.bin", "upload.txt"), dir.list()!!.sorted())
    }

    @Test
    fun removesOnlyViewCopiesOlderThanAnHour() {
        val dir = folder.root
        val now = 10L * 60 * 60 * 1000

        File(dir, "view1.img").apply { writeText("a"); setLastModified(now - 61 * 60 * 1000) }
        File(dir, "view2.img").apply { writeText("b"); setLastModified(now - 5 * 60 * 1000) }
        File(dir, "view3.png").apply { writeText("c"); setLastModified(0) }

        sweepUploadTemps(dir, now)

        assertEquals(listOf("view2.img", "view3.png"), dir.list()!!.sorted())
    }

    @Test
    fun onlyImageTypesGetAThumbnail() {
        assertEquals(listOf(true, true, false, false), listOf("image/png", "image/jpeg", "application/pdf", "text/plain").map(::isImageMime))
    }
}

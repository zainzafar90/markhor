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
}

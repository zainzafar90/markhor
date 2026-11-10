package local.markhor.mobile.composer

import java.io.ByteArrayInputStream
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class ComposerUploadCopyTest {
    @get:Rule
    val folder = TemporaryFolder()

    @Test
    fun overLimitFailsAndLeavesNoFile() {
        val target = File(folder.root, "upload1.bin")
        val result = copyBounded(ByteArrayInputStream(ByteArray(11)), target, 10)

        assertTrue(result.isFailure)
        assertFalse(target.exists())
    }

    @Test
    fun atLimitCopiesAllBytes() {
        val target = File(folder.root, "upload2.bin")
        val result = copyBounded(ByteArrayInputStream(ByteArray(10)), target, 10)

        assertTrue(result.isSuccess)
        assertEquals(10L, target.length())
    }
}

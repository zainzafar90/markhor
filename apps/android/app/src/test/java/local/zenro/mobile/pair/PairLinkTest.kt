package local.zenro.mobile.pair

import org.junit.Assert.assertEquals
import org.junit.Test

class PairLinkTest {
    @Test
    fun wrappedPasteBecomesOneLine() {
        assertEquals("https://mac.ts.net/#pair=abc", cleanLink(" https://mac.ts.net/\n#pair=abc \n"))
    }

    @Test
    fun overlongPasteIsCapped() {
        assertEquals(LinkLimit, cleanLink("a".repeat(LinkLimit + 10)).length)
    }
}

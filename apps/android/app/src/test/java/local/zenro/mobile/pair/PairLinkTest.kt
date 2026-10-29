package local.zenro.mobile.pair

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class PairLinkTest {
    @Test
    fun scannedPairLinksAreTrimmedAndAccepted() {
        assertEquals("https://mac.ts.net/#pair=abc", usableScannedLink(" \nhttps://mac.ts.net/#pair=abc  "))
        val wrapped = "zenro://pair?link=https%3A%2F%2Fmac.ts.net%2F%23pair%3Dabc"
        assertEquals(wrapped, usableScannedLink(wrapped))
    }

    @Test
    fun scannedTokensAndInvalidValuesAreRefused() {
        for (value in listOf(
            "https://mac.ts.net/#token=secret",
            "zenro://pair?link=https%3A%2F%2Fmac.ts.net%2F%23token%3Dsecret",
            "garbage",
            "https://mac.ts.net/",
            "zenro://pair?link=garbage",
        )) {
            assertNull(usableScannedLink(value))
        }
    }

    @Test
    fun wrappedPasteBecomesOneLine() {
        assertEquals("https://mac.ts.net/#pair=abc", cleanLink(" https://mac.ts.net/\n#pair=abc \n"))
    }

    @Test
    fun overlongPasteIsCapped() {
        assertEquals(LinkLimit, cleanLink("a".repeat(LinkLimit + 10)).length)
    }
}

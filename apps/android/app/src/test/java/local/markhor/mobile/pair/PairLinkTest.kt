package local.markhor.mobile.pair

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class PairLinkTest {
    @Test
    fun scannedPairLinksAreTrimmedAndAccepted() {
        assertEquals("https://mac.ts.net/#pair=abc", usableScannedLink(" \nhttps://mac.ts.net/#pair=abc  "))
        val wrapped = "markhor://pair?link=https%3A%2F%2Fmac.ts.net%2F%23pair%3Dabc"
        assertEquals(wrapped, usableScannedLink(wrapped))
        val old = "zenro://pair?link=https%3A%2F%2Fmac.ts.net%2F%23pair%3Dabc"
        assertEquals(old, usableScannedLink(old))
    }

    @Test
    fun scannedTokensAndInvalidValuesAreRefused() {
        for (value in listOf(
            "https://mac.ts.net/#token=secret",
            "markhor://pair?link=https%3A%2F%2Fmac.ts.net%2F%23token%3Dsecret",
            "garbage",
            "https://mac.ts.net/",
            "markhor://pair?link=garbage",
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

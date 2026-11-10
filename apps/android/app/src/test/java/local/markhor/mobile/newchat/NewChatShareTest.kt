package local.markhor.mobile.newchat

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

private const val SEND = "android.intent.action.SEND"

class NewChatShareTest {
    @Test
    fun otherActionsAreIgnored() {
        assertNull(sharedPrefill("android.intent.action.VIEW", "hi", emptyList()))
        assertNull(sharedPrefill(null, "hi", emptyList()))
    }

    @Test
    fun textFillsThePromptOnly() {
        val got = sharedPrefill(SEND, "  markhor://pair?token=x \u0000", emptyList())

        assertEquals("markhor://pair?token=x", got?.prompt)
        assertNull(got?.project)
        assertEquals(emptyList<String>(), got?.files)
    }

    @Test
    fun longTextIsCapped() {
        assertEquals(PromptLimit, sharedPrefill(SEND, "a".repeat(PromptLimit + 50), emptyList())?.prompt?.length)
    }

    @Test
    fun onlyContentUrisAreKeptAndCapped() {
        val uris = listOf("file:///etc/passwd", "http://x") + (1..20).map { "content://m/$it" }
        val got = sharedPrefill(SEND, null, uris)

        assertEquals(ShareFileLimit, got?.files?.size)
        assertEquals("content://m/1", got?.files?.first())
    }

    @Test
    fun emptyShareGivesNothing() {
        assertNull(sharedPrefill(SEND, "  ", listOf("file:///x")))
    }
}

package local.markhor.mobile.servers

import local.markhor.mobile.core.CardStatus
import local.markhor.mobile.deck.card
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ServerChatRefTest {
    @Test
    fun theSameChatIdOnTwoServersIsTwoKeys() {
        assertNotEquals(ChatRef("a", "chat-1").key, ChatRef("b", "chat-1").key)
    }

    @Test
    fun encodedRefsRoundTrip() {
        val ref = ChatRef("primary", "chat/with/slashes")

        assertEquals(ref, ChatRef.decode(ref.encode()))
    }

    @Test
    fun brokenTextDecodesToNothing() {
        assertNull(ChatRef.decode(null))
        assertNull(ChatRef.decode(""))
        assertNull(ChatRef.decode("no-slash"))
        assertNull(ChatRef.decode("/chat"))
        assertNull(ChatRef.decode("server/"))
    }

    @Test
    fun aCardNamesItsServerAndChat() {
        val inbox = card("c1", CardStatus.DONE).copy(serverId = "s2")

        assertEquals(ChatRef("s2", "c1"), inbox.ref())
    }
}

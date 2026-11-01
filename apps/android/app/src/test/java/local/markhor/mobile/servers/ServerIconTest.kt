package local.markhor.mobile.servers

import org.junit.Assert.assertEquals
import org.junit.Test

class ServerIconTest {
    @Test
    fun aMacNameOrHostPicksTheLaptop() {
        assertEquals(ServerKind.Laptop, serverKind("Zain's MacBook", "100.64.0.2"))
        assertEquals(ServerKind.Laptop, serverKind("Studio", "my-mac.tailnet.ts.net"))
        assertEquals(ServerKind.Laptop, serverKind("MAC mini", "10.0.0.2"))
    }

    @Test
    fun everythingElseIsAServer() {
        assertEquals(ServerKind.Server, serverKind("VPS", "vps.example.com"))
        assertEquals(ServerKind.Server, serverKind("Build box", "10.0.0.9"))
    }
}

package local.markhor.mobile.pair

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Test

class PairVaultSlotTest {
    @Test
    fun theFirstSlotKeepsTodaysStorageKey() {
        assertEquals("pairing-v2", vaultAccount("primary"))
    }

    @Test
    fun otherSlotsGetTheirOwnKey() {
        val a = vaultAccount("3f2c9a52-0000-4000-8000-000000000001")
        val b = vaultAccount("3f2c9a52-0000-4000-8000-000000000002")

        assertEquals("pairing-v2-3f2c9a52-0000-4000-8000-000000000001", a)
        assertNotEquals(a, b)
    }
}

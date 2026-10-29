package local.zenro.mobile.pair

import javax.crypto.AEADBadTagException
import local.zenro.mobile.core.VaultException
import org.junit.Assert.assertTrue
import org.junit.Test

class PairVaultMappingTest {
    @Test
    fun permanentFailureMapsToCorrupt() {
        assertTrue(mapped(AEADBadTagException("tag")) is VaultException.Corrupt)
    }

    @Test
    fun busyKeystoreMapsToTransient() {
        assertTrue(mapped(IllegalStateException("io")) is VaultException.Transient)
    }
}

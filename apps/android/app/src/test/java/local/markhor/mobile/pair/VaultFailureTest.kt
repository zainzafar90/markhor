package local.markhor.mobile.pair

import android.security.keystore.KeyPermanentlyInvalidatedException
import java.security.KeyStoreException
import java.security.UnrecoverableKeyException
import javax.crypto.AEADBadTagException
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class VaultFailureTest {
    @Test
    fun permanentFailuresMayWipe() {
        assertTrue(isPermanentVaultFailure(AEADBadTagException("tag")))
        assertTrue(isPermanentVaultFailure(KeyPermanentlyInvalidatedException()))
        assertTrue(isPermanentVaultFailure(IllegalArgumentException("base64")))
        assertTrue(isPermanentVaultFailure(VaultCorruptException(null)))
    }

    @Test
    fun transientKeystoreFailuresNeverWipe() {
        assertFalse(isPermanentVaultFailure(UnrecoverableKeyException("wrapped transient")))
        assertFalse(isPermanentVaultFailure(KeyStoreException("daemon busy")))
        assertFalse(isPermanentVaultFailure(IllegalStateException("io")))
    }
}

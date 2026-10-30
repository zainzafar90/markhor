package local.markhor.mobile.pair

import android.security.keystore.KeyPermanentlyInvalidatedException
import javax.crypto.AEADBadTagException

/* rust matches this marker to allow a wipe */
class VaultCorruptException(cause: Throwable?) :
    Exception("vault-corrupt: ${cause?.javaClass?.simpleName ?: "malformed"}")

/* only failures no retry can fix may wipe the vault */
fun isPermanentVaultFailure(error: Throwable): Boolean = when (error) {
    is VaultCorruptException,
    is AEADBadTagException,
    is KeyPermanentlyInvalidatedException,
    is IllegalArgumentException,
    -> true
    else -> false
}

package local.markhor.mobile.pair

import android.content.Context
import android.util.Log
import local.markhor.mobile.core.CredentialVault
import local.markhor.mobile.core.VaultException

private const val ACCOUNT = "pairing-v2"
private const val TAG = "MarkhorVault"

/* the core's vault, backed by the reviewed Keystore store */
class PairVault(context: Context) : CredentialVault {
    private val secrets = SecretVault(context)

    override fun load(): String? = guarded("read") { secrets.read(ACCOUNT) }

    override fun save(record: String) = guarded("write") { secrets.write(ACCOUNT, record) }

    override fun clear() = guarded("clear") { secrets.reset() }

    private fun <T> guarded(step: String, action: () -> T): T {
        try {
            return action()
        } catch (error: Exception) {
            Log.w(TAG, "$step failed: ${error.javaClass.simpleName}")

            throw mapped(error)
        }
    }
}

fun mapped(error: Exception): VaultException {
    val reason = error.javaClass.simpleName

    return if (isPermanentVaultFailure(error)) {
        VaultException.Corrupt(reason)
    } else {
        VaultException.Transient(reason)
    }
}

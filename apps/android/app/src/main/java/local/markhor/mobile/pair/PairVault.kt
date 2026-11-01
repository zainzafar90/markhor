package local.markhor.mobile.pair

import android.content.Context
import android.util.Log
import local.markhor.mobile.core.CredentialVault
import local.markhor.mobile.core.VaultException
import local.markhor.mobile.core.VaultFactory

private const val TAG = "MarkhorVault"

/* backed by the reviewed Keystore store */
class PairVault(context: Context, slot: String) : CredentialVault {
    private val secrets = SecretVault(context)
    private val account = vaultAccount(slot)

    override fun load(): String? = guarded("read") { secrets.read(account) }

    override fun save(record: String) = guarded("write") { secrets.write(account, record) }

    override fun clear() = guarded("clear") { secrets.remove(account) }

    private fun <T> guarded(step: String, action: () -> T): T {
        try {
            return action()
        } catch (error: Exception) {
            Log.w(TAG, "$step failed: ${error.javaClass.simpleName}")

            throw mapped(error)
        }
    }
}

class PairVaults(private val context: Context) : VaultFactory {
    override fun vault(slot: String): CredentialVault = PairVault(context, slot)
}

fun mapped(error: Exception): VaultException {
    val reason = error.javaClass.simpleName

    return if (isPermanentVaultFailure(error)) {
        VaultException.Corrupt(reason)
    } else {
        VaultException.Transient(reason)
    }
}

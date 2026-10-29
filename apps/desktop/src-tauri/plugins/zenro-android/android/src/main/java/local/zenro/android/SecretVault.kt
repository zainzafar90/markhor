package local.zenro.android

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyPermanentlyInvalidatedException
import android.security.keystore.KeyProperties
import android.util.Base64
import java.security.KeyStore
import java.security.UnrecoverableKeyException
import javax.crypto.AEADBadTagException
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

private const val KEY_ALIAS = "local.zenro.mobile.vault-v1"
private const val STORE_NAME = "zenro-vault"
private const val IV_BYTES = 12
private const val TAG_BITS = 128

/* rust matches this marker to allow a wipe */
class VaultCorruptException(cause: Throwable?) :
    Exception("vault-corrupt: ${cause?.javaClass?.simpleName ?: "malformed"}")

class SecretVault(context: Context) {
    private val prefs = context.getSharedPreferences(STORE_NAME, Context.MODE_PRIVATE)

    fun read(account: String): String? {
        val saved = prefs.getString(account, null) ?: return null

        try {
            return open(Base64.decode(saved, Base64.NO_WRAP))
        } catch (error: AEADBadTagException) {
            throw VaultCorruptException(error)
        } catch (error: KeyPermanentlyInvalidatedException) {
            throw VaultCorruptException(error)
        } catch (error: UnrecoverableKeyException) {
            throw VaultCorruptException(error)
        } catch (error: IllegalArgumentException) {
            throw VaultCorruptException(error)
        }
    }

    fun write(account: String, value: String) {
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.ENCRYPT_MODE, key())
        val sealed = cipher.iv + cipher.doFinal(value.toByteArray(Charsets.UTF_8))
        val saved = Base64.encodeToString(sealed, Base64.NO_WRAP)

        if (!prefs.edit().putString(account, saved).commit()) {
            throw IllegalStateException("Cannot save the secret.")
        }
    }

    fun reset() {
        if (!prefs.edit().clear().commit()) {
            throw IllegalStateException("Cannot clear the vault.")
        }

        val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }

        if (store.containsAlias(KEY_ALIAS)) {
            store.deleteEntry(KEY_ALIAS)
        }
    }

    private fun open(bytes: ByteArray): String {
        if (bytes.size <= IV_BYTES) {
            throw VaultCorruptException(null)
        }

        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(TAG_BITS, bytes, 0, IV_BYTES))

        return String(cipher.doFinal(bytes, IV_BYTES, bytes.size - IV_BYTES), Charsets.UTF_8)
    }

    private fun key(): SecretKey {
        val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        val existing = store.getKey(KEY_ALIAS, null) as? SecretKey

        return existing ?: createKey()
    }

    private fun createKey(): SecretKey {
        val spec = KeyGenParameterSpec.Builder(
            KEY_ALIAS,
            KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT,
        )
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(256)
            .build()

        return KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
            .apply { init(spec) }
            .generateKey()
    }
}

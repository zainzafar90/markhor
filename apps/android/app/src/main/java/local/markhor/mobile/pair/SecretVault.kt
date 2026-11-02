package local.markhor.mobile.pair

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

private const val KEY_ALIAS = "local.markhor.mobile.vault-v1"
private const val STORE_NAME = "markhor-vault"
private const val IV_BYTES = 12
private const val TAG_BITS = 128

/* every slot shares one key */
private val vaultLock = Any()

class SecretVault(context: Context) {
    private val prefs = context.getSharedPreferences(STORE_NAME, Context.MODE_PRIVATE)

    fun read(account: String): String? = synchronized(vaultLock) {
        val saved = prefs.getString(account, null) ?: return null

        try {
            return open(Base64.decode(saved, Base64.NO_WRAP))
        } catch (error: Exception) {
            if (!isPermanentVaultFailure(error)) {
                throw error
            }

            throw error as? VaultCorruptException ?: VaultCorruptException(error)
        }
    }

    fun write(account: String, value: String) = synchronized(vaultLock) {
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.ENCRYPT_MODE, key())
        val sealed = cipher.iv + cipher.doFinal(value.toByteArray(Charsets.UTF_8))
        val saved = Base64.encodeToString(sealed, Base64.NO_WRAP)

        if (!prefs.edit().putString(account, saved).commit()) {
            throw IllegalStateException("Cannot save the secret.")
        }
    }

    /* the key goes only with the last secret */
    fun remove(account: String): Unit = synchronized(vaultLock) {
        if (!prefs.edit().remove(account).commit()) {
            throw IllegalStateException("Cannot clear the vault.")
        }

        if (prefs.all.isNotEmpty()) {
            return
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

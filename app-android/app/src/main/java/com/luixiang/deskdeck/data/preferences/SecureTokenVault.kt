package com.luixiang.deskdeck.data.preferences

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import androidx.datastore.core.DataStore
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.flowOn
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.withContext
import java.nio.ByteBuffer
import java.security.KeyStore
import java.util.concurrent.atomic.AtomicInteger
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

private val Context.vaultDataStore: DataStore<Preferences> by preferencesDataStore(name = "deskdeck_secure_vault")

/**
 * Raised when the hardware-backed Android Keystore cannot encrypt a credential.
 * Callers must fail closed and avoid persisting plaintext or Base64 fallback tokens.
 */
class SecureVaultUnavailableException(
    message: String,
    cause: Throwable? = null
) : SecurityException(message, cause)

internal interface TokenCipher {
    fun encrypt(plainText: String): String
    fun decrypt(stored: String): String
}

/**
 * Hardware-backed Android Keystore AES-256-GCM vault for storing the Luixiang / DeskDeck
 * Bearer authentication token without writing plaintext credentials to DataStore or logs.
 *
 * Security invariants:
 * - Strictly fail-closed: refuses to write `"PLAIN:"` or unencrypted tokens if Keystore fails.
 * - Rejects and purges any legacy `"PLAIN:"` entry encountered on disk.
 * - All Keystore/Cipher operations run strictly on [Dispatchers.IO] and decrypted tokens are
 *   cached in memory keyed by ciphertext so repeated DataStore emissions never block the UI thread.
 */
class SecureTokenVault internal constructor(
    context: Context,
    private val cipher: TokenCipher
) {
    constructor(context: Context) : this(context, AndroidKeyStoreTokenCipher())

    private val appContext = context.applicationContext

    companion object {
        private const val KEYSTORE_PROVIDER = "AndroidKeyStore"
        private const val KEY_ALIAS = "luixiang_deskdeck_bridge_token_key"
        private const val TRANSFORMATION = "AES/GCM/NoPadding"
        private const val GCM_TAG_BITS = 128
        private const val PREFIX_AKS_V1 = "AKSv1:"
        private const val PREFIX_LEGACY_PLAIN = "PLAIN:"
        private val KEY_ENCRYPTED_TOKEN = stringPreferencesKey("encrypted_bearer_token")
    }

    private val cacheLock = Any()

    @Volatile
    private var cachedCiphertext: String? = null

    @Volatile
    private var cachedPlaintext: String = ""

    internal val decryptInvocationCount = AtomicInteger(0)

    val tokenFlow: Flow<String> = appContext.vaultDataStore.data
        .map { prefs -> prefs[KEY_ENCRYPTED_TOKEN].orEmpty() }
        .distinctUntilChanged()
        .map { encoded ->
            when {
                encoded.isBlank() -> {
                    synchronized(cacheLock) {
                        cachedCiphertext = ""
                        cachedPlaintext = ""
                    }
                    ""
                }
                encoded.startsWith(PREFIX_LEGACY_PLAIN) -> {
                    purgeStoredToken()
                    synchronized(cacheLock) {
                        cachedCiphertext = ""
                        cachedPlaintext = ""
                    }
                    ""
                }
                else -> decryptWithCache(encoded)
            }
        }
        .flowOn(Dispatchers.IO)

    suspend fun getToken(): String = withContext(Dispatchers.IO) {
        if (cachedCiphertext != null) return@withContext cachedPlaintext
        tokenFlow.first()
    }

    suspend fun saveToken(rawToken: String) = withContext(Dispatchers.IO) {
        val clean = rawToken.trim()
        synchronized(cacheLock) {
            if (cachedCiphertext != null && cachedPlaintext == clean) {
                return@withContext
            }
        }
        val encodedToStore = if (clean.isEmpty()) "" else cipher.encrypt(clean)
        if (clean.isNotEmpty() && !encodedToStore.startsWith(PREFIX_AKS_V1)) {
            throw SecureVaultUnavailableException("Token cipher returned an unsupported format.")
        }
        appContext.vaultDataStore.edit { prefs ->
            if (clean.isEmpty()) {
                prefs.remove(KEY_ENCRYPTED_TOKEN)
            } else {
                prefs[KEY_ENCRYPTED_TOKEN] = encodedToStore
            }
        }
        synchronized(cacheLock) {
            cachedCiphertext = encodedToStore
            cachedPlaintext = clean
        }
    }

    private suspend fun purgeStoredToken() {
        runCatching {
            appContext.vaultDataStore.edit { prefs ->
                prefs.remove(KEY_ENCRYPTED_TOKEN)
            }
        }
    }

    internal fun decryptWithCache(encoded: String): String {
        if (encoded.startsWith(PREFIX_LEGACY_PLAIN) || !encoded.startsWith(PREFIX_AKS_V1)) {
            return ""
        }
        synchronized(cacheLock) {
            if (cachedCiphertext == encoded) {
                return cachedPlaintext
            }
        }
        decryptInvocationCount.incrementAndGet()
        val decrypted = cipher.decrypt(encoded)
        synchronized(cacheLock) {
            cachedCiphertext = encoded
            cachedPlaintext = decrypted
        }
        return decrypted
    }

    private class AndroidKeyStoreTokenCipher : TokenCipher {
        private val keyLock = Any()

        @Volatile
        private var cachedSecretKey: SecretKey? = null

        private fun getOrCreateKey(): SecretKey {
            cachedSecretKey?.let { return it }
            return synchronized(keyLock) {
                cachedSecretKey?.let { return@synchronized it }
                val loaded = runCatching {
                    val keyStore = KeyStore.getInstance(KEYSTORE_PROVIDER).apply { load(null) }
                    val existing = keyStore.getKey(KEY_ALIAS, null) as? SecretKey
                    if (existing != null) return@runCatching existing

                    val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, KEYSTORE_PROVIDER)
                    val spec = KeyGenParameterSpec.Builder(
                        KEY_ALIAS,
                        KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT
                    )
                        .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                        .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                        .setKeySize(256)
                        .build()
                    generator.init(spec)
                    generator.generateKey()
                }.getOrElse { err ->
                    throw SecureVaultUnavailableException(
                        "Android Keystore unavailable; refusing to persist Bridge token unencrypted.",
                        err
                    )
                }
                cachedSecretKey = loaded
                loaded
            }
        }

        override fun encrypt(plainText: String): String {
            val key = getOrCreateKey()
            return runCatching {
                val cipher = Cipher.getInstance(TRANSFORMATION)
                cipher.init(Cipher.ENCRYPT_MODE, key)
                val iv = cipher.iv
                val cipherBytes = cipher.doFinal(plainText.toByteArray(Charsets.UTF_8))
                val packed = ByteBuffer.allocate(4 + iv.size + cipherBytes.size)
                    .putInt(iv.size)
                    .put(iv)
                    .put(cipherBytes)
                    .array()
                "$PREFIX_AKS_V1${Base64.encodeToString(packed, Base64.NO_WRAP)}"
            }.getOrElse { err ->
                throw SecureVaultUnavailableException(
                    "Failed to encrypt Bridge token with Android Keystore.",
                    err
                )
            }
        }

        override fun decrypt(stored: String): String {
            if (!stored.startsWith(PREFIX_AKS_V1)) return ""
            val key = runCatching { getOrCreateKey() }.getOrNull() ?: return ""
            return runCatching {
                val packed = Base64.decode(stored.removePrefix(PREFIX_AKS_V1), Base64.NO_WRAP)
                val buf = ByteBuffer.wrap(packed)
                val ivLen = buf.int
                if (ivLen <= 0 || ivLen > 32) return ""
                val iv = ByteArray(ivLen)
                buf.get(iv)
                val cipherBytes = ByteArray(buf.remaining())
                buf.get(cipherBytes)
                val cipher = Cipher.getInstance(TRANSFORMATION)
                cipher.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(GCM_TAG_BITS, iv))
                String(cipher.doFinal(cipherBytes), Charsets.UTF_8)
            }.getOrDefault("")
        }
    }
}

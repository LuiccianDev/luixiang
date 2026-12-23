package com.luixiang.deskdeck

import android.app.Application
import android.content.pm.ApplicationInfo
import android.util.Base64
import androidx.test.core.app.ApplicationProvider
import com.luixiang.deskdeck.data.bridge.BridgeOkHttpFactory
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.ConnectionMode
import com.luixiang.deskdeck.data.preferences.SecureTokenVault
import com.luixiang.deskdeck.data.preferences.SecureVaultUnavailableException
import kotlinx.coroutines.runBlocking
import okhttp3.TlsVersion
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class SecurityHardeningUnitTest {

    @Test
    fun secureTokenVault_failsClosedWithoutKeystore_andNeverStoresPlainFallback() = runBlocking {
        val app = ApplicationProvider.getApplicationContext<Application>()
        val vault = SecureTokenVault(app)

        try {
            vault.saveToken("sensitive-bridge-token")
            fail("Expected SecureVaultUnavailableException when AndroidKeyStore is unavailable")
        } catch (_: SecureVaultUnavailableException) {
            // Expected fail-closed behavior in Robolectric / unavailable Keystore environments
        }

        assertEquals("", vault.getToken())
    }

    @Test
    fun secureTokenVault_rejectsLegacyPlainPrefix() {
        val app = ApplicationProvider.getApplicationContext<Application>()
        val vault = SecureTokenVault(app)
        val legacyPlain = "PLAIN:" + Base64.encodeToString(
            "leaked-token".toByteArray(Charsets.UTF_8),
            Base64.NO_WRAP
        )

        assertEquals("", vault.decryptWithCache(legacyPlain))
        assertEquals("", vault.decryptWithCache("UNSUPPORTED:abc123"))
        assertEquals(0, vault.decryptInvocationCount.get())
    }

    @Test
    fun bridgeOkHttpFactory_requiresPinInWifiLan_andRestrictsToTls13() {
        val missingPinConfig = BridgeConfig(
            mode = ConnectionMode.WIFI_LAN,
            host = "192.168.1.42",
            port = 8765,
            certSha256 = ""
        )
        try {
            BridgeOkHttpFactory.createClient(configProvider = { missingPinConfig })
            fail("Expected SecurityException when WIFI_LAN lacks SHA-256 certificate pin")
        } catch (_: SecurityException) {
            // Expected fail-closed behavior
        }

        val validPinConfig = missingPinConfig.copy(
            certSha256 = "0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF"
        )
        val client = BridgeOkHttpFactory.createClient(configProvider = { validPinConfig })
        assertEquals(1, client.connectionSpecs.size)
        val spec = client.connectionSpecs.first()
        assertTrue(spec.isTls)
        assertEquals(listOf(TlsVersion.TLS_1_3), spec.tlsVersions)
        assertFalse(spec.tlsVersions.orEmpty().contains(TlsVersion.TLS_1_2))
    }

    @Test
    fun androidManifest_disablesAutoBackup() {
        val app = ApplicationProvider.getApplicationContext<Application>()
        val backupEnabled = (app.applicationInfo.flags and ApplicationInfo.FLAG_ALLOW_BACKUP) != 0
        assertFalse("android:allowBackup must be false to protect vault DataStore", backupEnabled)
    }
}

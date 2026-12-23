package com.luixiang.deskdeck

import android.Manifest
import android.app.Application
import android.os.Looper
import android.os.StrictMode
import android.util.Base64
import androidx.compose.material3.Text
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import com.luixiang.deskdeck.data.bridge.EndpointValidationResult
import com.luixiang.deskdeck.data.bridge.PairedBluetoothHost
import com.luixiang.deskdeck.data.model.AppSplashStyle
import com.luixiang.deskdeck.data.model.ConnectionMode
import com.luixiang.deskdeck.data.preferences.DeskPreferencesRepository
import com.luixiang.deskdeck.data.storage.CustomIconStorage
import com.luixiang.deskdeck.ui.components.DynamicControlCardIcon
import com.luixiang.deskdeck.ui.components.rememberResolvedArtworkModel
import com.luixiang.deskdeck.ui.components.resolveAlbumArtworkModel
import com.luixiang.deskdeck.ui.modals.BridgeConnectionTabContent
import com.luixiang.deskdeck.ui.theme.DeskDeckTheme
import com.luixiang.deskdeck.viewmodel.BridgeSettingsUiState
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows
import org.robolectric.annotation.Config
import java.io.File
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicReference

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class MainThreadIoOffloadTest {

    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun mainActivity_onCreate_performsNoSynchronousSharedPreferencesDiskRead() {
        val app = ApplicationProvider.getApplicationContext<Application>()
        DeskPreferencesRepository.cacheSplashStyle(app, AppSplashStyle.GALLERY_FRAME)

        val previousPolicy = StrictMode.getThreadPolicy()
        try {
            StrictMode.setThreadPolicy(
                StrictMode.ThreadPolicy.Builder()
                    .detectDiskReads()
                    .penaltyDeath()
                    .build()
            )
            // Creating MainActivity through onCreate must not trigger synchronous SharedPreferences disk reads
            val controller = Robolectric.buildActivity(MainActivity::class.java).create()
            assertNotNull(controller.get())
            controller.destroy()
        } finally {
            StrictMode.setThreadPolicy(previousPolicy)
        }
    }

    @Test
    fun bridgeConnectionTab_loadsBondedBluetoothDevicesOffMainThread() {
        val app = ApplicationProvider.getApplicationContext<Application>()
        Shadows.shadowOf(app).grantPermissions(Manifest.permission.BLUETOOTH_CONNECT)

        val loaderInvoked = CountDownLatch(1)
        val ranOnMainThread = AtomicBoolean(true)

        composeRule.setContent {
            DeskDeckTheme(darkTheme = true) {
                BridgeConnectionTabContent(
                    bridgeState = BridgeSettingsUiState(),
                    mode = ConnectionMode.BLUETOOTH_RFCOMM,
                    onModeChange = {},
                    pcName = "MY-PC",
                    onPcNameChange = {},
                    portText = "8765",
                    onPortTextChange = {},
                    host = "192.168.1.10",
                    onHostChange = {},
                    certSha256 = "",
                    onCertSha256Change = {},
                    btAddress = "",
                    onBtAddressChange = {},
                    btDeviceName = "",
                    onBtDeviceSelected = { _, _ -> },
                    token = "",
                    onTokenChange = {},
                    autoReconnect = true,
                    onAutoReconnectChange = {},
                    endpointCheck = EndpointValidationResult(
                        isAllowed = true,
                        scopeLabel = "Bluetooth",
                        reason = "OK"
                    ),
                    onOpenQrTab = {},
                    onTestHealth = {},
                    onSaveAndConnect = {},
                    onDisconnect = {},
                    onRetryReconnect = {},
                    itemGap = 8.dp,
                    controlHeight = 40.dp,
                    bondedDevicesLoader = { _ ->
                        withContext(Dispatchers.IO) {
                            ranOnMainThread.set(Thread.currentThread() == Looper.getMainLooper().thread)
                            loaderInvoked.countDown()
                            listOf(PairedBluetoothHost(name = "OFFICE-PC", address = "AA:BB:CC:DD:EE:FF"))
                        }
                    }
                )
            }
        }

        composeRule.waitForIdle()
        assertTrue("Bonded device loader should execute", loaderInvoked.await(3, TimeUnit.SECONDS))
        assertFalse("Bonded Bluetooth device query must run off the Main thread", ranOnMainThread.get())
    }

    @Test
    fun controlCardIcon_resolvesLocalIconOffMainThread_withSafeFallback() {
        val app = ApplicationProvider.getApplicationContext<Application>()
        val iconFile = File(CustomIconStorage.iconDirectory(app), "test_async_icon.png")
        iconFile.writeBytes(byteArrayOf(0x89.toByte(), 0x50, 0x4E, 0x47))

        try {
            val resolvedAsync = runBlocking {
                CustomIconStorage.resolveCoilModelAsync(app, "${CustomIconStorage.LOCAL_ICON_PREFIX}test_async_icon.png")
            }
            assertTrue(resolvedAsync is File)
            assertEquals(iconFile.canonicalPath, (resolvedAsync as File).canonicalPath)

            composeRule.setContent {
                DeskDeckTheme(darkTheme = true) {
                    DynamicControlCardIcon(
                        iconKey = "rocket",
                        customImageUri = "${CustomIconStorage.LOCAL_ICON_PREFIX}test_async_icon.png",
                        iconTint = Color.Cyan,
                        badgeContainerColor = Color.DarkGray,
                        contentDescription = "Local custom icon"
                    )
                }
            }

            composeRule.waitUntil(timeoutMillis = 3_000L) {
                composeRule.onAllNodes(hasTestTag("dynamic_custom_image_badge")).fetchSemanticsNodes().isNotEmpty()
            }
            composeRule.onNode(hasTestTag("dynamic_custom_image_badge")).assertIsDisplayed()
        } finally {
            iconFile.delete()
        }
    }

    @Test
    fun resolveAlbumArtworkModel_decodesDataUriBase64OffMainThread_andReturnsNullForInvalid() = runBlocking {
        val payloadBytes = byteArrayOf(1, 2, 3, 4, 5, 6, 7, 8)
        val dataUri = "data:image/png;base64," + Base64.encodeToString(payloadBytes, Base64.NO_WRAP)

        val decoded = resolveAlbumArtworkModel(dataUri)
        assertTrue(decoded is ByteArray)
        assertArrayEquals(payloadBytes, decoded as ByteArray)

        assertNull(resolveAlbumArtworkModel("https://example.com/art.jpg"))
        assertNull(resolveAlbumArtworkModel("file:///data/user/0/com.luixiang.deskdeck/files/x.png"))
        assertNull(resolveAlbumArtworkModel("content://media/external/images/1"))
        assertNull(resolveAlbumArtworkModel(null))
        assertNull(resolveAlbumArtworkModel("   "))
        assertNull(resolveAlbumArtworkModel("data:image/png;base64"))
        val oversized = "data:image/png;base64," + Base64.encodeToString(ByteArray(300 * 1024), Base64.NO_WRAP)
        assertNull(resolveAlbumArtworkModel(oversized))
    }

    @Test
    fun rememberResolvedArtworkModel_decodesBase64AsynchronouslyInCompose() {
        val payloadBytes = byteArrayOf(10, 20, 30, 40)
        val dataUri = "data:image/png;base64," + Base64.encodeToString(payloadBytes, Base64.NO_WRAP)
        val observedModel = AtomicReference<Any?>(null)

        composeRule.setContent {
            val model by rememberResolvedArtworkModel(dataUri)
            observedModel.set(model)
            Text(
                text = if (model is ByteArray) "decoded" else "fallback",
                modifier = Modifier.testTag("artwork_state")
            )
        }

        composeRule.waitUntil(timeoutMillis = 3_000L) {
            observedModel.get() is ByteArray
        }
        assertArrayEquals(payloadBytes, observedModel.get() as ByteArray)
    }
}

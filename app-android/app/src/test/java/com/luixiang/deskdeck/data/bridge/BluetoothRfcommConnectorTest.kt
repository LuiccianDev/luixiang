package com.luixiang.deskdeck.data.bridge

import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.ConnectionMode
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.nio.charset.StandardCharsets

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class BluetoothRfcommConnectorTest {

    @Test(timeout = 5_000L)
    fun validator_accepts_valid_bluetooth_mac_and_rejects_invalid() {
        val valid = BridgeEndpointValidator.validate(
            BridgeConfig(
                mode = ConnectionMode.BLUETOOTH_RFCOMM,
                bluetoothDeviceAddress = "aa:bb:cc:dd:ee:ff",
                bluetoothDeviceName = "LUIXIANG-LAPTOP"
            )
        )
        assertTrue(valid.isAllowed)
        assertTrue(valid.scopeLabel.contains("Bluetooth RFCOMM"))

        val missing = BridgeEndpointValidator.validate(
            BridgeConfig(
                mode = ConnectionMode.BLUETOOTH_RFCOMM,
                bluetoothDeviceAddress = ""
            )
        )
        assertFalse(missing.isAllowed)
        assertEquals("MissingBluetoothDevice", missing.errorCode)

        val malformed = BridgeEndpointValidator.validate(
            BridgeConfig(
                mode = ConnectionMode.BLUETOOTH_RFCOMM,
                bluetoothDeviceAddress = "not-a-mac"
            )
        )
        assertFalse(malformed.isAllowed)
        assertEquals("InvalidBluetoothMac", malformed.errorCode)
    }

    @Test(timeout = 5_000L)
    fun rfcomm_stream_session_completes_auth_and_forwards_messages() = runBlocking {
        val serverScript = buildString {
            appendLine("""{"type":"auth_ack","ok":true,"protocolVersion":"1.2","bindMode":"bluetooth_rfcomm"}""")
            appendLine("""{"type":"hello_ack","serverName":"LUIXIANG-PC","protocolVersion":"1.2","bindMode":"bluetooth_rfcomm"}""")
            appendLine("""{"type":"pong","timestampMs":123}""")
        }
        val clientIn = ByteArrayInputStream(serverScript.toByteArray(StandardCharsets.UTF_8))
        val clientOut = ByteArrayOutputStream()
        val receivedByClient = mutableListOf<String>()

        val config = BridgeConfig(
            mode = ConnectionMode.BLUETOOTH_RFCOMM,
            bluetoothDeviceAddress = "AA:BB:CC:DD:EE:FF",
            authToken = "secret-bt-token"
        )

        BluetoothRfcommConnector.runRfcommStreamSession(
            input = clientIn,
            output = clientOut,
            config = config,
            onConnected = { send ->
                send("""{"type":"hello","client":"DeskDeck-Android","protocolVersion":"1.2"}""")
            },
            onTextMessage = { msg -> receivedByClient.add(msg) },
            pingIntervalMs = 60_000L,
            ioDispatcher = Dispatchers.IO
        )

        val sentLines = clientOut
            .toString(StandardCharsets.UTF_8.name())
            .lines()
            .filter { it.isNotBlank() }

        assertEquals(2, sentLines.size)
        val authJson = JSONObject(sentLines[0])
        assertEquals("auth", authJson.optString("type"))
        assertEquals("secret-bt-token", authJson.optString("token"))
        assertTrue(sentLines[1].contains("hello"))

        assertEquals(1, receivedByClient.size)
        assertTrue(receivedByClient.first().contains("hello_ack"))
    }

    @Test(timeout = 5_000L)
    fun rfcomm_stream_session_throws_on_auth_rejection() = runBlocking {
        val serverScript = """{"type":"auth_ack","ok":false,"error":"UNAUTHORIZED"}""" + "\n"
        val clientIn = ByteArrayInputStream(serverScript.toByteArray(StandardCharsets.UTF_8))
        val clientOut = ByteArrayOutputStream()

        val config = BridgeConfig(
            mode = ConnectionMode.BLUETOOTH_RFCOMM,
            bluetoothDeviceAddress = "AA:BB:CC:DD:EE:FF",
            authToken = "bad-token"
        )

        var rejected = false
        try {
            BluetoothRfcommConnector.runRfcommStreamSession(
                input = clientIn,
                output = clientOut,
                config = config,
                onConnected = {},
                onTextMessage = {},
                pingIntervalMs = 60_000L,
                ioDispatcher = Dispatchers.IO
            )
        } catch (e: BluetoothAuthRejectedException) {
            rejected = true
            assertEquals("UNAUTHORIZED", e.errorCode)
        }

        assertTrue(rejected)
    }
}

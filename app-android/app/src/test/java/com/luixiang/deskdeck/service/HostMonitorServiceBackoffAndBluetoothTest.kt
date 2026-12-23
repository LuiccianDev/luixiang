package com.luixiang.deskdeck.service

import android.content.Intent
import com.luixiang.deskdeck.data.bridge.ExponentialBackoffReconnectStrategy
import com.luixiang.deskdeck.data.bridge.ReconnectPolicy
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.ConnectionMode
import com.luixiang.deskdeck.data.model.TelemetryTransportMode
import com.luixiang.deskdeck.data.telemetry.HostTelemetryRepository
import io.ktor.client.HttpClient
import io.ktor.client.engine.mock.MockEngine
import io.ktor.client.engine.mock.respond
import io.ktor.http.HttpHeaders
import io.ktor.http.HttpStatusCode
import io.ktor.http.headersOf
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import java.util.concurrent.atomic.AtomicInteger

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class HostMonitorServiceBackoffAndBluetoothTest {

    private var activeService: HostMonitorService? = null

    @After
    fun tearDown() {
        activeService?.onDestroy()
        activeService = null
    }

    private fun createService(): HostMonitorService {
        return Robolectric.buildService(HostMonitorService::class.java)
            .create()
            .get()
            .also { activeService = it }
    }

    @Test
    fun httpPolling_increasesBackoffOnConsecutiveFailures_andResetsOnSuccess() = runBlocking {
        val service = createService()
        var nowMs = 10_000L
        service.clockMs = { nowMs }
        service.httpBackoffStrategy = ExponentialBackoffReconnectStrategy(
            policy = ReconnectPolicy(
                initialDelayMs = 1_500L,
                maxDelayMs = 30_000L,
                backoffFactor = 2.0,
                jitterRatio = 0.0
            )
        )

        val requestCount = AtomicInteger(0)
        var shouldSucceed = false
        val validMetricsJson = """{"cpu":42,"cpuTemp":55,"ramUsed":12.5,"ramTotal":32.0,"ping":8}"""

        val mockClient = HttpClient(MockEngine {
            requestCount.incrementAndGet()
            if (shouldSucceed) {
                respond(
                    content = validMetricsJson,
                    status = HttpStatusCode.OK,
                    headers = headersOf(HttpHeaders.ContentType, "application/json")
                )
            } else {
                respond(
                    content = "host offline",
                    status = HttpStatusCode.ServiceUnavailable
                )
            }
        })
        service.httpClientFactory = { mockClient }

        val usbConfig = BridgeConfig(mode = ConnectionMode.USB_ADB, port = 8765)

        // Failure 1 -> backoff 1500ms
        assertFalse(service.pollHttpMetricsOnce(usbConfig))
        assertEquals(1, requestCount.get())
        assertEquals(1, service.httpFailureCount)
        assertEquals(1_500L, service.currentHttpBackoffDelayMs)

        // Within backoff window -> skipped with zero HTTP requests
        nowMs += 1_000L
        assertFalse(service.pollHttpMetricsOnce(usbConfig))
        assertEquals(1, requestCount.get())

        // After 1500ms -> Failure 2 -> backoff 3000ms
        nowMs += 500L
        assertFalse(service.pollHttpMetricsOnce(usbConfig))
        assertEquals(2, requestCount.get())
        assertEquals(2, service.httpFailureCount)
        assertEquals(3_000L, service.currentHttpBackoffDelayMs)

        // Within 3000ms window -> skipped
        nowMs += 2_000L
        assertFalse(service.pollHttpMetricsOnce(usbConfig))
        assertEquals(2, requestCount.get())

        // After 3000ms -> Failure 3 -> backoff 6000ms
        nowMs += 1_000L
        assertFalse(service.pollHttpMetricsOnce(usbConfig))
        assertEquals(3, requestCount.get())
        assertEquals(3, service.httpFailureCount)
        assertEquals(6_000L, service.currentHttpBackoffDelayMs)

        // Advance past 6000ms and succeed -> resets backoff completely
        nowMs += 6_000L
        shouldSucceed = true
        assertTrue(service.pollHttpMetricsOnce(usbConfig))
        assertEquals(4, requestCount.get())
        assertEquals(0, service.httpFailureCount)
        assertEquals(0L, service.currentHttpBackoffDelayMs)
        assertEquals(0L, service.nextHttpPollAllowedAtMs)

        mockClient.close()
    }

    @Test
    fun actionRefreshNow_resetsHttpBackoffImmediately() = runBlocking {
        val service = createService()
        var nowMs = 50_000L
        service.clockMs = { nowMs }
        service.httpBackoffStrategy = ExponentialBackoffReconnectStrategy(
            policy = ReconnectPolicy(
                initialDelayMs = 2_000L,
                maxDelayMs = 30_000L,
                backoffFactor = 2.0,
                jitterRatio = 0.0
            )
        )

        val requestCount = AtomicInteger(0)
        val mockClient = HttpClient(MockEngine {
            requestCount.incrementAndGet()
            respond(content = "offline", status = HttpStatusCode.ServiceUnavailable)
        })
        service.httpClientFactory = { mockClient }
        service.wsClientFactory = { mockClient }

        val usbConfig = BridgeConfig(mode = ConnectionMode.USB_ADB, port = 8765)
        service.setConfigForTesting(usbConfig)

        // Trigger two consecutive failures -> 4000ms backoff
        assertFalse(service.pollHttpMetricsOnce(usbConfig))
        nowMs += 2_000L
        assertFalse(service.pollHttpMetricsOnce(usbConfig))
        assertEquals(2, service.httpFailureCount)
        assertEquals(4_000L, service.currentHttpBackoffDelayMs)

        // Trigger ACTION_REFRESH_NOW -> backoff resets immediately
        val refreshIntent = Intent(service, HostMonitorService::class.java).apply {
            action = HostMonitorService.ACTION_REFRESH_NOW
        }
        service.onStartCommand(refreshIntent, 0, 1)

        assertEquals(0, service.httpFailureCount)
        assertEquals(0L, service.currentHttpBackoffDelayMs)
        assertEquals(0L, service.nextHttpPollAllowedAtMs)

        mockClient.close()
    }

    @Test
    fun bluetoothMode_gatesWebSocketAndHttpPolling_withZeroNetworkRequests() = runBlocking {
        val service = createService()
        val httpCalls = AtomicInteger(0)
        val wsCalls = AtomicInteger(0)

        val mockHttpClient = HttpClient(MockEngine {
            httpCalls.incrementAndGet()
            respond(content = "{}", status = HttpStatusCode.OK)
        })
        service.httpClientFactory = {
            httpCalls.incrementAndGet()
            mockHttpClient
        }
        service.wsClientFactory = {
            wsCalls.incrementAndGet()
            mockHttpClient
        }

        val btConfig = BridgeConfig(
            mode = ConnectionMode.BLUETOOTH_RFCOMM,
            bluetoothDeviceAddress = "AA:BB:CC:DD:EE:FF",
            bluetoothDeviceName = "LUIXIANG-PC"
        )
        service.setConfigForTesting(btConfig)

        // Both openWebSocket and pollHttpMetricsOnce must return early with 0 network calls
        service.openWebSocket(btConfig)
        val polled = service.pollHttpMetricsOnce(btConfig, force = true)

        assertFalse(polled)
        assertEquals(0, wsCalls.get())
        assertEquals(0, httpCalls.get())

        val status = HostTelemetryRepository.monitorStatus.value
        assertTrue(status.isServiceRunning)
        assertEquals(TelemetryTransportMode.PREVIEW, status.transportMode)
        assertTrue(
            "Expected Bluetooth paused detail, got: ${status.statusDetail}",
            status.statusDetail.contains("Bluetooth", ignoreCase = true) &&
                status.statusDetail.contains("paused", ignoreCase = true)
        )

        mockHttpClient.close()
    }
}

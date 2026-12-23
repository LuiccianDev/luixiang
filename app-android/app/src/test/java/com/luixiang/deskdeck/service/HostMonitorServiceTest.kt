package com.luixiang.deskdeck.service

import com.luixiang.deskdeck.data.model.AlertMetricType
import com.luixiang.deskdeck.data.model.AlertThresholds
import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.ConnectionMode
import com.luixiang.deskdeck.data.model.DiskUsage
import com.luixiang.deskdeck.data.model.SystemTelemetry
import com.luixiang.deskdeck.data.model.TelemetryTransportMode
import com.luixiang.deskdeck.data.telemetry.HostTelemetryRepository
import io.ktor.client.HttpClient
import io.ktor.client.engine.mock.MockEngine
import io.ktor.client.engine.mock.MockEngineConfig
import io.ktor.client.engine.mock.respond
import io.ktor.client.plugins.ClientRequestException
import io.ktor.client.request.get
import io.ktor.http.ContentType
import io.ktor.http.HttpHeaders
import io.ktor.http.HttpStatusCode
import io.ktor.http.headersOf
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.cancel
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import java.io.IOException
import java.util.concurrent.atomic.AtomicInteger

@OptIn(ExperimentalCoroutinesApi::class)
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class HostMonitorServiceTest {

    private fun validUsbConfig(token: String = "token-abc"): BridgeConfig = BridgeConfig(
        mode = ConnectionMode.USB_ADB,
        host = "127.0.0.1",
        port = 8765,
        authToken = token,
        pcName = "Desk-PC",
        autoReconnect = true
    )

    private fun createService(
        scope: CoroutineScope,
        dispatcher: kotlinx.coroutines.CoroutineDispatcher,
        clock: () -> Long
    ): HostMonitorService {
        val controller = Robolectric.buildService(HostMonitorService::class.java).create()
        val service = controller.get()
        // Stop background DataStore collectors from onCreate so tests control config/thresholds deterministically
        service.serviceScope.cancel()
        service.serviceScope = scope
        service.ioDispatcher = dispatcher
        service.clockMs = clock
        service.currentConfig = validUsbConfig()
        service.currentThresholds = AlertThresholds(alertsEnabled = true, refreshIntervalMs = 1_000L)
        return service
    }

    @Test
    fun `extractAuthRejectionCode identifies ResponseException 401 and 403 and message patterns`() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        val service = createService(backgroundScope, dispatcher) { 10_000L }

        // Real Ktor ResponseException (ClientRequestException) for 401 and 403
        for (status in listOf(HttpStatusCode.Unauthorized, HttpStatusCode.Forbidden)) {
            val client = HttpClient(MockEngine { respond("denied", status = status) }) {
                expectSuccess = true
            }
            val ex = try {
                client.get("http://127.0.0.1:8765/api/metrics")
                null
            } catch (e: ClientRequestException) {
                e
            }
            client.close()
            assertEquals(status.value, service.extractAuthRejectionCode(ex!!))
        }

        // Message-based detection
        assertEquals(401, service.extractAuthRejectionCode(RuntimeException("HTTP 401 error")))
        assertEquals(401, service.extractAuthRejectionCode(RuntimeException("server returned unauthorized")))
        assertEquals(403, service.extractAuthRejectionCode(RuntimeException("HTTP 403")))
        assertEquals(403, service.extractAuthRejectionCode(RuntimeException("Access Forbidden")))
        assertNull(service.extractAuthRejectionCode(IOException("Connection timed out")))
    }

    @Test
    fun `markAuthRejected sets authRejected flag and updates repository status to PREVIEW`() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        val service = createService(backgroundScope, dispatcher) { 10_000L }

        service.markAuthRejected(401)

        assertTrue(service.authRejected)
        val status = HostTelemetryRepository.monitorStatus.value
        assertEquals(TelemetryTransportMode.PREVIEW, status.transportMode)
        assertNull(status.latencyMs)
        assertTrue(status.statusDetail.contains("HTTP 401"))
    }

    @Test
    fun `pollHttpMetricsOnce publishes metrics on 200, marks auth rejected on 401 and 403, and handles errors`() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        var now = 50_000L
        val service = createService(backgroundScope, dispatcher) { now }

        var capturedAuth: String? = null
        var capturedOrigin: String? = null
        val okEngine = MockEngine { request ->
            capturedAuth = request.headers[HttpHeaders.Authorization]
            capturedOrigin = request.headers[HttpHeaders.Origin]
            now += 15L
            respond(
                content = """{"type":"system","cpuPercent":63,"cpuTempC":58,"ramUsedGb":18.0,"ramTotalGb":32.0}""",
                status = HttpStatusCode.OK,
                headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
            )
        }
        service.httpClientFactory = { HttpClient(okEngine) { expectSuccess = false } }

        assertTrue(service.pollHttpMetricsOnce(validUsbConfig("my-secret")))
        assertEquals("Bearer my-secret", capturedAuth)
        assertNull(capturedOrigin)
        assertFalse(service.authRejected)
        assertEquals(63, HostTelemetryRepository.telemetry.value.cpuPercent)
        assertEquals(TelemetryTransportMode.HTTP_POLL, HostTelemetryRepository.monitorStatus.value.transportMode)
        assertEquals(15L, HostTelemetryRepository.monitorStatus.value.latencyMs)

        // HTTP 401 -> authRejected = true
        service.httpClientFactory = {
            HttpClient(MockEngine { respond("no", status = HttpStatusCode.Unauthorized) }) { expectSuccess = false }
        }
        assertFalse(service.pollHttpMetricsOnce(validUsbConfig()))
        assertTrue(service.authRejected)
        assertTrue(HostTelemetryRepository.monitorStatus.value.statusDetail.contains("HTTP 401"))

        // HTTP 403 -> authRejected = true
        service.authRejected = false
        service.httpClientFactory = {
            HttpClient(MockEngine { respond("no", status = HttpStatusCode.Forbidden) }) { expectSuccess = false }
        }
        assertFalse(service.pollHttpMetricsOnce(validUsbConfig()))
        assertTrue(service.authRejected)
        assertTrue(HostTelemetryRepository.monitorStatus.value.statusDetail.contains("HTTP 403"))

        // HTTP 500 & blank body return false
        service.authRejected = false
        service.httpClientFactory = {
            HttpClient(MockEngine { respond("err", status = HttpStatusCode.InternalServerError) }) { expectSuccess = false }
        }
        assertFalse(service.pollHttpMetricsOnce(validUsbConfig()))
        assertFalse(service.authRejected)

        service.httpClientFactory = {
            HttpClient(MockEngine { respond("   ", status = HttpStatusCode.OK) }) { expectSuccess = false }
        }
        assertFalse(service.pollHttpMetricsOnce(validUsbConfig()))

        // Invalid endpoint does not invoke HTTP client
        val calls = AtomicInteger(0)
        service.httpClientFactory = {
            HttpClient(MockEngine {
                calls.incrementAndGet()
                respond("{}", status = HttpStatusCode.OK)
            }) { expectSuccess = false }
        }
        val invalidWifi = BridgeConfig(mode = ConnectionMode.WIFI_LAN, host = "192.168.1.9", certSha256 = "")
        assertFalse(service.pollHttpMetricsOnce(invalidWifi))
        assertEquals(0, calls.get())
    }

    @Test(expected = CancellationException::class)
    fun `pollHttpMetricsOnce propagates CancellationException`() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        val service = createService(backgroundScope, dispatcher) { 10_000L }
        service.httpClientFactory = {
            HttpClient(MockEngine { throw CancellationException("cancelled") }) { expectSuccess = false }
        }

        service.pollHttpMetricsOnce(validUsbConfig())
    }

    @Test
    fun `openWebSocket validates endpoint, streams telemetry frames, and handles auth rejection`() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        var now = 20_000L
        val service = createService(backgroundScope, dispatcher) { now }

        // 1. Endpoint validation failure updates status to PREVIEW
        val invalidWifi = BridgeConfig(mode = ConnectionMode.WIFI_LAN, host = "192.168.1.20", certSha256 = "")
        service.openWebSocket(invalidWifi)
        assertEquals(TelemetryTransportMode.PREVIEW, HostTelemetryRepository.monitorStatus.value.transportMode)
        assertFalse(service.wsConnected)

        // 2. Live WebSocket session publishes telemetry and updates lastWsFrameMs
        val releaseWs = CompletableDeferred<Unit>()
        service.wsSessionHandler = { _, onConnected, onTextFrame ->
            onConnected()
            now += 250L
            onTextFrame("""{"type":"system","cpuPercent":44,"pingMs":7}""")
            releaseWs.await()
        }
        service.openWebSocket(validUsbConfig())
        runCurrent()

        assertTrue(service.wsConnected)
        assertEquals(20_250L, service.lastWsFrameMs)
        assertEquals(44, HostTelemetryRepository.telemetry.value.cpuPercent)
        assertEquals(TelemetryTransportMode.WEBSOCKET, HostTelemetryRepository.monitorStatus.value.transportMode)
        assertEquals(7L, HostTelemetryRepository.monitorStatus.value.latencyMs)

        releaseWs.complete(Unit)
        runCurrent()
        assertFalse(service.wsConnected)

        // 3. Auth rejection inside openWebSocket triggers markAuthRejected
        service.wsSessionHandler = { _, _, _ ->
            throw RuntimeException("WebSocket upgrade failed: 401 Unauthorized")
        }
        service.openWebSocket(validUsbConfig())
        runCurrent()
        assertTrue(service.authRejected)
        assertEquals(TelemetryTransportMode.PREVIEW, HostTelemetryRepository.monitorStatus.value.transportMode)
    }

    @Test
    fun `startMonitoringPipeline falls back to HTTP_POLL when WS is stale and stops polling when authRejected`() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        var now = 100_000L
        val service = createService(backgroundScope, dispatcher) { now }
        service.currentThresholds = AlertThresholds(alertsEnabled = false, refreshIntervalMs = 1_000L)

        // WS immediately fails with non-auth IOException so pipeline falls back to HTTP
        service.wsSessionHandler = { _, _, _ -> throw IOException("WS unavailable") }

        val httpCalls = AtomicInteger(0)
        var return401 = false
        service.httpClientFactory = {
            HttpClient(
                MockEngine(
                    MockEngineConfig().apply {
                        this.dispatcher = dispatcher
                        addHandler {
                            httpCalls.incrementAndGet()
                            if (return401) {
                                respond("unauthorized", status = HttpStatusCode.Unauthorized)
                            } else {
                                respond(
                                    content = """{"type":"system","cpuPercent":52,"ramUsedGb":12.0,"ramTotalGb":32.0}""",
                                    status = HttpStatusCode.OK,
                                    headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
                                )
                            }
                        }
                    }
                )
            ) { expectSuccess = false }
        }

        service.startMonitoringPipeline()
        runCurrent()

        assertTrue(httpCalls.get() >= 1)
        assertEquals(TelemetryTransportMode.HTTP_POLL, HostTelemetryRepository.monitorStatus.value.transportMode)
        assertEquals(52, HostTelemetryRepository.telemetry.value.cpuPercent)

        // Next poll returns 401 -> authRejected becomes true and subsequent ticks do NOT poll HTTP
        return401 = true
        now += 1_000L
        advanceTimeBy(1_000L)
        runCurrent()

        assertTrue(service.authRejected)
        assertEquals(TelemetryTransportMode.PREVIEW, HostTelemetryRepository.monitorStatus.value.transportMode)
        val callsAtAuthReject = httpCalls.get()

        now += 3_000L
        advanceTimeBy(3_000L)
        runCurrent()
        assertEquals(callsAtAuthReject, httpCalls.get())

        service.closeWebSocket()
    }

    @Test
    fun `evaluateThresholds and fireThresholdAlertIfReady enforce 60-second cooldown per key`() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        var now = 1_000_000L
        val service = createService(backgroundScope, dispatcher) { now }

        val highTelemetry = SystemTelemetry(
            cpuPercent = 92,
            cpuTempC = 88,
            gpuTempC = 86,
            ramUsedGb = 30f,
            ramTotalGb = 32f,
            disks = listOf(DiskUsage(drive = "C:", percent = 95, usedGb = 950f, totalGb = 1000f))
        )
        val thresholds = AlertThresholds(
            alertsEnabled = true,
            cpuThresholdPercent = 85,
            ramThresholdPercent = 85,
            diskThresholdPercent = 90,
            cpuTempThresholdC = 85,
            gpuTempThresholdC = 85
        )

        // When alertsEnabled is false, nothing is emitted
        val beforeDisabled = HostTelemetryRepository.recentAlerts.value.map { it.id }.toSet()
        service.evaluateThresholds(highTelemetry, thresholds.copy(alertsEnabled = false))
        assertEquals(beforeDisabled, HostTelemetryRepository.recentAlerts.value.map { it.id }.toSet())

        // First evaluation emits alerts for CPU, CPU_TEMP, GPU_TEMP, RAM, and DISK
        service.evaluateThresholds(highTelemetry, thresholds)
        val firstBatch = HostTelemetryRepository.recentAlerts.value.filter { it.timestampMs == now }
        val emittedTypes = firstBatch.map { it.metricType }.toSet()
        assertEquals(
            setOf(
                AlertMetricType.CPU,
                AlertMetricType.CPU_TEMP,
                AlertMetricType.GPU_TEMP,
                AlertMetricType.RAM,
                AlertMetricType.DISK
            ),
            emittedTypes
        )

        // Within 60-second cooldown (+59_999 ms) -> suppressed
        now += 59_999L
        service.fireThresholdAlertIfReady(
            key = "cpu",
            metricType = AlertMetricType.CPU,
            title = "CPU High",
            message = "Suppressed",
            currentPercent = 95,
            thresholdPercent = 85,
            nowMs = now
        )
        assertTrue(HostTelemetryRepository.recentAlerts.value.none { it.timestampMs == now })

        // At 60_000 ms after first fire -> allowed again
        now += 1L
        service.fireThresholdAlertIfReady(
            key = "cpu",
            metricType = AlertMetricType.CPU,
            title = "CPU High Again",
            message = "Allowed after cooldown",
            currentPercent = 96,
            thresholdPercent = 85,
            nowMs = now
        )
        val afterCooldown = HostTelemetryRepository.recentAlerts.value.filter { it.timestampMs == now }
        assertEquals(1, afterCooldown.size)
        assertEquals("CPU High Again", afterCooldown.single().title)
    }
}

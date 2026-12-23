package com.luixiang.deskdeck.data.bridge

import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.ConnectionMode
import io.ktor.client.HttpClient
import io.ktor.client.engine.mock.MockEngine
import io.ktor.client.engine.mock.respond
import io.ktor.http.ContentType
import io.ktor.http.HttpHeaders
import io.ktor.http.HttpStatusCode
import io.ktor.http.content.OutgoingContent
import io.ktor.http.headersOf
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.runTest
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import java.io.IOException
import java.util.concurrent.atomic.AtomicInteger

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class BridgeRestClientTest {

    private fun validUsbConfig(token: String = "secret-token-123"): BridgeConfig = BridgeConfig(
        mode = ConnectionMode.USB_ADB,
        host = "127.0.0.1",
        port = 8765,
        authToken = token,
        pcName = "Studio-PC"
    )

    @Test
    fun `testConnection returns reachable with server metadata and sends Bearer auth without Origin`() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        var capturedAuth: String? = null
        var capturedOrigin: String? = null
        var capturedUrl: String? = null

        val mockEngine = MockEngine { request ->
            capturedUrl = request.url.toString()
            capturedAuth = request.headers[HttpHeaders.Authorization]
            capturedOrigin = request.headers[HttpHeaders.Origin]
            respond(
                content = """{"serverName":"Luixiang Host","version":"1.2.4","protocolVersion":"1.2"}""",
                status = HttpStatusCode.OK,
                headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
            )
        }
        val client = BridgeRestClient(
            restClientProvider = { HttpClient(mockEngine) { expectSuccess = false } },
            ioDispatcher = dispatcher
        )

        val result = client.testConnection(validUsbConfig())

        assertTrue(result.reachable)
        assertEquals("http://127.0.0.1:8765/api/health", capturedUrl)
        assertEquals("Bearer secret-token-123", capturedAuth)
        assertNull(capturedOrigin)
        assertEquals("1.2.4", result.serverVersion)
        assertEquals("1.2", result.protocolVersion)
        assertTrue(result.message.contains("Luixiang Host v1.2.4 OK"))
    }

    @Test
    fun `testConnection falls back to server field and PC Companion when metadata is sparse`() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        val mockEngine = MockEngine {
            respond(
                content = """{"server":"FallbackBox"}""",
                status = HttpStatusCode.OK,
                headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
            )
        }
        val client = BridgeRestClient(
            restClientProvider = { HttpClient(mockEngine) { expectSuccess = false } },
            ioDispatcher = dispatcher
        )

        val result = client.testConnection(validUsbConfig(token = ""))
        assertTrue(result.reachable)
        assertTrue(result.message.contains("FallbackBox OK"))
        assertNull(result.serverVersion)
        assertNull(result.protocolVersion)
    }

    @Test
    fun `testConnection handles HTTP 401 and 403 auth rejections`() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)

        for (code in listOf(HttpStatusCode.Unauthorized, HttpStatusCode.Forbidden)) {
            val mockEngine = MockEngine {
                respond(content = """{"error":"auth"}""", status = code)
            }
            val client = BridgeRestClient(
                restClientProvider = { HttpClient(mockEngine) { expectSuccess = false } },
                ioDispatcher = dispatcher
            )

            val result = client.testConnection(validUsbConfig())
            assertFalse(result.reachable)
            assertTrue(result.message.contains("Unauthorized (HTTP ${code.value})"))
        }
    }

    @Test
    fun `testConnection handles HTTP 500 and network exceptions`() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)

        val serverErrorClient = BridgeRestClient(
            restClientProvider = {
                HttpClient(MockEngine { respond(content = "fail", status = HttpStatusCode.InternalServerError) }) {
                    expectSuccess = false
                }
            },
            ioDispatcher = dispatcher
        )
        val serverErr = serverErrorClient.testConnection(validUsbConfig())
        assertFalse(serverErr.reachable)
        assertTrue(serverErr.message.contains("HTTP 500"))

        val networkErrorClient = BridgeRestClient(
            restClientProvider = {
                HttpClient(MockEngine { throw IOException("Connection refused") }) {
                    expectSuccess = false
                }
            },
            ioDispatcher = dispatcher
        )
        val netErr = networkErrorClient.testConnection(validUsbConfig())
        assertFalse(netErr.reachable)
        assertTrue(netErr.message.contains("Unreachable"))
        assertTrue(netErr.message.contains("Connection refused"))
    }

    @Test
    fun `testConnection rejects invalid endpoint before making any HTTP call`() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        val calls = AtomicInteger(0)
        val mockEngine = MockEngine {
            calls.incrementAndGet()
            respond(content = "{}", status = HttpStatusCode.OK)
        }
        val client = BridgeRestClient(
            restClientProvider = { HttpClient(mockEngine) { expectSuccess = false } },
            ioDispatcher = dispatcher
        )

        // Wi-Fi LAN without pinned SHA-256 certificate is rejected by BridgeEndpointValidator
        val invalidWifi = BridgeConfig(
            mode = ConnectionMode.WIFI_LAN,
            host = "192.168.1.50",
            port = 8765,
            certSha256 = ""
        )
        val result = client.testConnection(invalidWifi)

        assertFalse(result.reachable)
        assertEquals(0, calls.get())
        assertTrue(result.message.isNotBlank())
    }

    @Test(expected = CancellationException::class)
    fun `testConnection propagates CancellationException`() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        val mockEngine = MockEngine { throw CancellationException("cancelled") }
        val client = BridgeRestClient(
            restClientProvider = { HttpClient(mockEngine) { expectSuccess = false } },
            ioDispatcher = dispatcher
        )

        client.testConnection(validUsbConfig())
    }

    @Test
    fun `postFallbackCommand invokes onResponseBody when server returns JSON body`() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        var sentPayload: String? = null
        var receivedBody: String? = null
        var fallbackAck: BridgeCommandAck? = null

        val mockEngine = MockEngine { request ->
            val body = request.body as? OutgoingContent.ByteArrayContent
            sentPayload = body?.bytes()?.decodeToString()
            respond(
                content = """{"type":"ack","requestId":"req-1","ok":true}""",
                status = HttpStatusCode.OK,
                headers = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())
            )
        }
        val client = BridgeRestClient(
            restClientProvider = { HttpClient(mockEngine) { expectSuccess = false } },
            ioDispatcher = dispatcher
        )

        val payload = JSONObject()
            .put("type", "shelf_push")
            .put("requestId", "req-1")
            .put("title", "Note")

        val ok = client.postFallbackCommand(
            config = validUsbConfig(),
            endpoint = "/api/shelf/push",
            bodyJson = payload,
            onResponseBody = { receivedBody = it },
            onFallbackAck = { fallbackAck = it }
        )

        assertTrue(ok)
        assertTrue(sentPayload!!.contains("shelf_push"))
        assertEquals("""{"type":"ack","requestId":"req-1","ok":true}""", receivedBody)
        assertNull(fallbackAck)
    }

    @Test
    fun `postFallbackCommand emits fallback ack when 2xx response body is blank`() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        var receivedBody: String? = null
        var fallbackAck: BridgeCommandAck? = null

        val mockEngine = MockEngine {
            respond(content = "", status = HttpStatusCode.NoContent)
        }
        val client = BridgeRestClient(
            restClientProvider = { HttpClient(mockEngine) { expectSuccess = false } },
            ioDispatcher = dispatcher
        )

        val payload = JSONObject()
            .put("type", "shelf_push")
            .put("requestId", "req-empty")

        val ok = client.postFallbackCommand(
            config = validUsbConfig(),
            endpoint = "/api/shelf/push",
            bodyJson = payload,
            onResponseBody = { receivedBody = it },
            onFallbackAck = { fallbackAck = it }
        )

        assertTrue(ok)
        assertNull(receivedBody)
        assertEquals("req-empty", fallbackAck?.requestId)
        assertEquals("shelf_push", fallbackAck?.commandType)
        assertEquals(true, fallbackAck?.ok)
        assertEquals("HTTP 204 OK", fallbackAck?.message)
    }

    @Test
    fun `postFallbackCommand rejects invalid URLs and handles non-2xx and IO exceptions`() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        val calls = AtomicInteger(0)
        val mockEngine = MockEngine {
            calls.incrementAndGet()
            respond(content = "", status = HttpStatusCode.BadGateway)
        }
        val client = BridgeRestClient(
            restClientProvider = { HttpClient(mockEngine) { expectSuccess = false } },
            ioDispatcher = dispatcher
        )

        // Query token in endpoint is forbidden by validateOutboundRequest
        val rejected = client.postFallbackCommand(
            config = validUsbConfig(),
            endpoint = "/api/shelf/push?token=abc",
            bodyJson = JSONObject().put("type", "shelf_push"),
            onResponseBody = {},
            onFallbackAck = {}
        )
        assertFalse(rejected)
        assertEquals(0, calls.get())

        // Non-2xx returns false without fallback ack
        var ackCalled = false
        val failedStatus = client.postFallbackCommand(
            config = validUsbConfig(),
            endpoint = "/api/shelf/push",
            bodyJson = JSONObject().put("type", "shelf_push"),
            onResponseBody = {},
            onFallbackAck = { ackCalled = true }
        )
        assertFalse(failedStatus)
        assertFalse(ackCalled)

        // IO exception returns false
        val ioClient = BridgeRestClient(
            restClientProvider = {
                HttpClient(MockEngine { throw IOException("timeout") }) { expectSuccess = false }
            },
            ioDispatcher = dispatcher
        )
        assertFalse(
            ioClient.postFallbackCommand(
                config = validUsbConfig(),
                endpoint = "/api/shelf/push",
                bodyJson = JSONObject().put("type", "shelf_push"),
                onResponseBody = {},
                onFallbackAck = {}
            )
        )
    }

    @Test(expected = CancellationException::class)
    fun `postFallbackCommand propagates CancellationException`() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        val client = BridgeRestClient(
            restClientProvider = {
                HttpClient(MockEngine { throw CancellationException("cancelled") }) { expectSuccess = false }
            },
            ioDispatcher = dispatcher
        )

        client.postFallbackCommand(
            config = validUsbConfig(),
            endpoint = "/api/shelf/push",
            bodyJson = JSONObject().put("type", "shelf_push"),
            onResponseBody = {},
            onFallbackAck = {}
        )
    }
}

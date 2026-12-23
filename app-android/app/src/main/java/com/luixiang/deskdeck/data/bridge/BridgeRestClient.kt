package com.luixiang.deskdeck.data.bridge

import com.luixiang.deskdeck.data.model.BridgeConfig
import io.ktor.client.HttpClient
import io.ktor.client.request.get
import io.ktor.client.request.post
import io.ktor.client.request.setBody
import io.ktor.client.statement.bodyAsText
import io.ktor.http.ContentType
import io.ktor.http.contentType
import io.ktor.http.isSuccess
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.withContext
import org.json.JSONObject

/**
 * REST transport helper for DeskDeck Bridge v1.2 health checks and allow-listed
 * HTTP fallback commands (e.g., `/api/shelf/push`) using validated endpoints and
 * Bearer authentication without `Origin` headers.
 */
internal class BridgeRestClient(
    private val restClientProvider: (BridgeConfig) -> HttpClient,
    private val ioDispatcher: CoroutineDispatcher
) {

    suspend fun testConnection(config: BridgeConfig): BridgeHealthResult = withContext(ioDispatcher) {
        val validation = BridgeEndpointValidator.validate(config)
        if (!validation.isAllowed) {
            return@withContext BridgeHealthResult(
                reachable = false,
                latencyMs = 0L,
                message = validation.reason
            )
        }

        val healthUrl = "${config.httpBaseUrl}/api/health"
        val reqCheck = BridgeEndpointValidator.validateOutboundRequest(healthUrl, config.mode)
        if (!reqCheck.isAllowed) {
            return@withContext BridgeHealthResult(
                reachable = false,
                latencyMs = 0L,
                message = reqCheck.reason
            )
        }

        val start = System.currentTimeMillis()
        try {
            val response = restClientProvider(config).get(healthUrl) {
                applyBearerAuth(config)
            }
            val elapsed = System.currentTimeMillis() - start
            val statusCode = response.status.value
            val bodyStr = response.bodyAsText()

            if (response.status.isSuccess()) {
                val parsed = runCatching { JSONObject(bodyStr) }.getOrNull()
                val serverName = parsed?.optStringOrNull("serverName")
                    ?: parsed?.optStringOrNull("server")
                    ?: "PC Companion"
                val serverVersion = parsed?.optStringOrNull("version")
                val protocolVersion = parsed?.optStringOrNull("protocolVersion")
                val verSuffix = if (serverVersion != null) " v$serverVersion" else ""
                BridgeHealthResult(
                    reachable = true,
                    latencyMs = elapsed,
                    message = "$serverName$verSuffix OK (${elapsed} ms · ${validation.scopeLabel})",
                    serverVersion = serverVersion,
                    protocolVersion = protocolVersion
                )
            } else if (statusCode == 401 || statusCode == 403) {
                BridgeHealthResult(
                    reachable = false,
                    latencyMs = elapsed,
                    message = "Unauthorized (HTTP $statusCode) — verify Bearer token matches PC server."
                )
            } else {
                BridgeHealthResult(
                    reachable = false,
                    latencyMs = elapsed,
                    message = "HTTP $statusCode from ${config.effectiveHost}:${config.port}"
                )
            }
        } catch (ce: CancellationException) {
            throw ce
        } catch (e: Exception) {
            val elapsed = System.currentTimeMillis() - start
            BridgeHealthResult(
                reachable = false,
                latencyMs = elapsed,
                message = "Unreachable (${config.effectiveHost}:${config.port}) — ${e.localizedMessage ?: "Timeout"}"
            )
        }
    }

    suspend fun postFallbackCommand(
        config: BridgeConfig,
        endpoint: String,
        bodyJson: JSONObject,
        onResponseBody: (String) -> Unit,
        onFallbackAck: (BridgeCommandAck) -> Unit
    ): Boolean {
        val targetUrl = "${config.httpBaseUrl}$endpoint"
        val urlCheck = BridgeEndpointValidator.validateOutboundRequest(targetUrl, config.mode)
        if (!urlCheck.isAllowed) {
            return false
        }

        return withContext(ioDispatcher) {
            try {
                val response = restClientProvider(config).post(targetUrl) {
                    applyBearerAuth(config)
                    contentType(ContentType.Application.Json)
                    setBody(bodyJson.toString())
                }
                val respBody = response.bodyAsText()
                if (respBody.isNotBlank()) {
                    onResponseBody(respBody)
                } else if (response.status.isSuccess()) {
                    val fallbackAck = BridgeCommandAck(
                        requestId = bodyJson.optString("requestId", ""),
                        commandType = bodyJson.optString("type", endpoint),
                        ok = true,
                        message = "HTTP ${response.status.value} OK"
                    )
                    onFallbackAck(fallbackAck)
                }
                response.status.isSuccess()
            } catch (ce: CancellationException) {
                throw ce
            } catch (_: Exception) {
                false
            }
        }
    }
}

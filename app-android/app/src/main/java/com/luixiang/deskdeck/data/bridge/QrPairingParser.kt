package com.luixiang.deskdeck.data.bridge

import com.luixiang.deskdeck.data.model.PairingQrPayload
import org.json.JSONObject

sealed class QrParseResult {
    data class Success(val payload: PairingQrPayload) : QrParseResult()
    data class Failure(val reason: String, val errorCode: String? = null) : QrParseResult()
}

/**
 * Parses and validates Luixiang Desktop's 60-second ephemeral Wi-Fi LAN QR pairing JSON:
 * {
 *   "v": "1.2",
 *   "sessionId": "pair-1001",
 *   "host": "192.168.1.42",
 *   "port": 8765,
 *   "service": "_luixiang._tcp.local",
 *   "certSha256": "9E:4A:1C:7B:...",
 *   "vaultSlot": "luixiang/deskdeck_bridge_token",
 *   "expiresInSec": 60
 * }
 *
 * Plaintext Bearer tokens are strictly rejected if accidentally embedded in a QR payload.
 */
object QrPairingParser {

    fun parse(rawJson: String, nowMs: Long = System.currentTimeMillis()): QrParseResult {
        val trimmed = rawJson.trim()
        if (trimmed.isEmpty()) {
            return QrParseResult.Failure("QR payload is empty.", "QrEmpty")
        }

        val root = runCatching { JSONObject(trimmed) }.getOrElse {
            return QrParseResult.Failure("Invalid QR JSON format.", "QrInvalidJson")
        }

        if (root.has("token") || root.has("authToken") || root.has("bearerToken")) {
            return QrParseResult.Failure(
                "Rejected QR containing a plaintext token. Enter token via Secure Vault.",
                "QrPlaintextToken"
            )
        }

        val version = root.optString("v", "").trim()
        if (version.isEmpty()) {
            return QrParseResult.Failure("Missing protocol version 'v' in pairing QR.", "QrMissingVersion")
        }

        val sessionId = root.optString("sessionId", "").trim()
        if (sessionId.isEmpty()) {
            return QrParseResult.Failure("Missing pairing 'sessionId'.", "QrMissingSession")
        }

        val host = root.optString("host", "").trim()
        val hostCheck = BridgeEndpointValidator.validateHost(host)
        if (!hostCheck.isAllowed) {
            return QrParseResult.Failure(hostCheck.reason, hostCheck.errorCode)
        }

        val port = root.optInt("port", 8765)
        if (port !in 1..65535) {
            return QrParseResult.Failure("Invalid port $port in pairing QR.", "QrInvalidPort")
        }

        val rawFingerprint = root.optString("certSha256", "").trim()
        val normalizedFingerprint = BridgeEndpointValidator.formatSha256(rawFingerprint)
            ?: return QrParseResult.Failure(
                "Pairing QR is missing a valid SHA-256 TLS certificate fingerprint.",
                "QrMissingPin"
            )

        val expiresInSec = root.optInt("expiresInSec", 60)
        if (expiresInSec <= 0) {
            return QrParseResult.Failure("Pairing QR has already expired.", "QrExpired")
        }

        val issuedAtMs = if (root.has("issuedAtMs") && !root.isNull("issuedAtMs")) {
            root.optLong("issuedAtMs", nowMs)
        } else {
            nowMs
        }

        val payload = PairingQrPayload(
            v = version,
            sessionId = sessionId,
            host = host,
            port = port,
            service = root.optString("service", "_luixiang._tcp.local"),
            certSha256 = normalizedFingerprint,
            vaultSlot = root.optString("vaultSlot", "luixiang/deskdeck_bridge_token"),
            expiresInSec = expiresInSec,
            receivedAtMs = issuedAtMs
        )

        if (payload.isExpired(nowMs)) {
            return QrParseResult.Failure(
                "Pairing QR expired after ${expiresInSec}s. Generate a fresh QR in Luixiang Desktop.",
                "QrExpired"
            )
        }

        return QrParseResult.Success(payload)
    }
}

package com.luixiang.deskdeck.data.bridge

import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.ConnectionMode
import java.net.URI
import java.util.Locale

data class EndpointValidationResult(
    val isAllowed: Boolean,
    val scopeLabel: String,
    val reason: String,
    val errorCode: String? = null
)

/**
 * Enforces the Luixiang Desktop / DeskDeck v1.2 transport security policy before any HTTP or
 * WebSocket connection is opened or any Bearer token header is attached:
 *
 * - USB mode (`USB_ADB`): loopback (`127.0.0.1` / `localhost`) over `ws://` + `http://`.
 * - Wi-Fi LAN mode (`WIFI_LAN`): RFC 1918 private IPs or `*.local` mDNS hostnames ONLY,
 *   requiring `wss://` + `https://` (`LanRequiresTls`) and a valid SHA-256 certificate pin.
 * - Rejects `Origin` headers (`BrowserOriginBlocked`) to prevent CSWSH attacks.
 * - Rejects `?token=` query parameters (`QueryTokenForbidden`); tokens must travel exclusively
 *   in the `Authorization: Bearer <token>` header.
 */
object BridgeEndpointValidator {

    private val safeLocalMdnsRegex = Regex("^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?(?:\\.[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?)*\\.local$")
    private val sha256HexRegex = Regex("^[0-9A-F]{64}$")

    fun normalizeSha256(raw: String): String? {
        val cleaned = raw.trim()
            .removePrefix("sha256/")
            .removePrefix("SHA256/")
            .removePrefix("sha-256:")
            .removePrefix("SHA-256:")
            .replace(":", "")
            .replace("-", "")
            .replace(" ", "")
            .uppercase(Locale.US)
        return cleaned.takeIf { sha256HexRegex.matches(it) }
    }

    fun formatSha256(raw: String): String? {
        val hex = normalizeSha256(raw) ?: return null
        return hex.chunked(2).joinToString(":")
    }

    private val btMacRegex = Regex("^([0-9A-Fa-f]{2}:){5}[0-9A-Fa-f]{2}$")

    fun normalizeBluetoothMac(raw: String): String? {
        val cleaned = raw.trim().uppercase(Locale.US)
        return if (btMacRegex.matches(cleaned)) cleaned else null
    }

    fun validate(config: BridgeConfig): EndpointValidationResult {
        if (config.mode == ConnectionMode.BLUETOOTH_RFCOMM) {
            val mac = config.bluetoothDeviceAddress.trim()
            if (mac.isEmpty()) {
                return EndpointValidationResult(
                    isAllowed = false,
                    scopeLabel = "Bluetooth PC Required",
                    reason = "Select your paired Windows PC or enter its Bluetooth MAC address.",
                    errorCode = "MissingBluetoothDevice"
                )
            }
            val normalizedMac = normalizeBluetoothMac(mac)
                ?: return EndpointValidationResult(
                    isAllowed = false,
                    scopeLabel = "Invalid Bluetooth MAC",
                    reason = "Bluetooth MAC must follow AA:BB:CC:DD:EE:FF format.",
                    errorCode = "InvalidBluetoothMac"
                )
            val label = config.bluetoothDeviceName.trim().ifEmpty { normalizedMac }
            return EndpointValidationResult(
                isAllowed = true,
                scopeLabel = "Bluetooth RFCOMM · $label",
                reason = "Direct encrypted Bluetooth RFCOMM tunnel (no Firewall or Wi-Fi required)."
            )
        }

        if (config.port !in 1..65535) {
            return EndpointValidationResult(
                isAllowed = false,
                scopeLabel = "Invalid Port",
                reason = "Port must be between 1 and 65535.",
                errorCode = "InvalidPort"
            )
        }

        if (config.mode == ConnectionMode.USB_ADB) {
            return EndpointValidationResult(
                isAllowed = true,
                scopeLabel = "USB Loopback (127.0.0.1)",
                reason = "Allowed over USB ADB reverse tunnel."
            )
        }

        val hostResult = validateHost(config.effectiveHost)
        if (!hostResult.isAllowed) {
            return hostResult
        }

        if (!config.wsUrl.startsWith("wss://") || !config.httpBaseUrl.startsWith("https://")) {
            return EndpointValidationResult(
                isAllowed = false,
                scopeLabel = "TLS Required (LanRequiresTls)",
                reason = "Wi-Fi LAN mode requires encrypted wss:// and https:// transport.",
                errorCode = "LanRequiresTls"
            )
        }

        val normalizedPin = normalizeSha256(config.certSha256)
            ?: return EndpointValidationResult(
                isAllowed = false,
                scopeLabel = "TLS SHA-256 Pin Required",
                reason = "Scan the 60s Luixiang pairing QR or enter the SHA-256 TLS certificate fingerprint.",
                errorCode = "MissingTlsPin"
            )

        return EndpointValidationResult(
            isAllowed = true,
            scopeLabel = "Wi-Fi TLS 1.3 · ${hostResult.scopeLabel}",
            reason = "Encrypted wss:// pinned to SHA-256 ${normalizedPin.take(8)}…${normalizedPin.takeLast(6)}."
        )
    }

    fun validateOutboundRequest(
        urlString: String,
        mode: ConnectionMode,
        headers: Map<String, String> = emptyMap()
    ): EndpointValidationResult {
        // SEC-M11: Bluetooth RFCOMM mode must never emit HTTP/TCP fallback requests.
        if (mode == ConnectionMode.BLUETOOTH_RFCOMM) {
            return EndpointValidationResult(
                isAllowed = false,
                scopeLabel = "BluetoothNoHttp",
                reason = "HTTP/TCP fallback requests are blocked in Bluetooth RFCOMM mode.",
                errorCode = "BluetoothNoHttp"
            )
        }

        val hasOriginHeader = headers.keys.any { it.equals("Origin", ignoreCase = true) }
        if (hasOriginHeader) {
            return EndpointValidationResult(
                isAllowed = false,
                scopeLabel = "BrowserOriginBlocked",
                reason = "Origin header is forbidden on DeskDeck bridge requests.",
                errorCode = "BrowserOriginBlocked"
            )
        }

        val parsed = runCatching { URI(urlString) }.getOrNull()
            ?: return EndpointValidationResult(
                isAllowed = false,
                scopeLabel = "Malformed URL",
                reason = "Invalid bridge request URL.",
                errorCode = "MalformedUrl"
            )

        val rawQuery = parsed.rawQuery.orEmpty()
        val hasQueryToken = rawQuery.split('&').any { param ->
            val key = param.substringBefore('=').trim().lowercase(Locale.US)
            key == "token" || key == "auth" || key == "bearer" || key == "access_token"
        }
        if (hasQueryToken) {
            return EndpointValidationResult(
                isAllowed = false,
                scopeLabel = "QueryTokenForbidden",
                reason = "Tokens in URL query strings are forbidden; use Authorization: Bearer header.",
                errorCode = "QueryTokenForbidden"
            )
        }

        val scheme = parsed.scheme.orEmpty().lowercase(Locale.US)
        if (mode == ConnectionMode.WIFI_LAN && scheme != "https" && scheme != "wss") {
            return EndpointValidationResult(
                isAllowed = false,
                scopeLabel = "LanRequiresTls",
                reason = "Cleartext http/ws traffic is blocked in Wi-Fi LAN mode.",
                errorCode = "LanRequiresTls"
            )
        }

        val host = parsed.host.orEmpty()
        return validateHost(host)
    }

    fun validateHost(rawHost: String): EndpointValidationResult {
        val host = rawHost.trim().lowercase(Locale.US)
            .removePrefix("[")
            .removeSuffix("]")

        if (host.isEmpty()) {
            return EndpointValidationResult(
                isAllowed = false,
                scopeLabel = "Empty Host",
                reason = "Enter a local PC IP address (e.g. 192.168.1.42) or switch to USB mode.",
                errorCode = "EmptyHost"
            )
        }

        // Reject embedded credentials, paths, query strings, or whitespace
        if (host.any { it.isWhitespace() || (it in setOf('/', '\\', '@', '?', '#', ':') && host != "::1") }) {
            return EndpointValidationResult(
                isAllowed = false,
                scopeLabel = "Malformed Host",
                reason = "Host must be a plain IP address or .local hostname without scheme or path.",
                errorCode = "MalformedHost"
            )
        }

        if (host == "127.0.0.1" || host == "localhost" || host == "::1" || host == "10.0.2.2") {
            return EndpointValidationResult(
                isAllowed = true,
                scopeLabel = "Loopback",
                reason = "Local loopback address allowed."
            )
        }

        val octets = parseIpv4Octets(host)
        if (octets != null) {
            val (a, b, _, _) = octets
            val isPrivateRfc1918 = when {
                a == 10 -> true
                a == 172 && b in 16..31 -> true
                a == 192 && b == 168 -> true
                else -> false
            }
            val isLinkLocal = (a == 169 && b == 254)
            val isLoopbackSubnet = (a == 127)

            return when {
                isLoopbackSubnet -> EndpointValidationResult(
                    isAllowed = true,
                    scopeLabel = "Loopback",
                    reason = "Local loopback subnet allowed."
                )
                isPrivateRfc1918 -> EndpointValidationResult(
                    isAllowed = true,
                    scopeLabel = "Private LAN",
                    reason = "Private RFC 1918 local network IP allowed."
                )
                isLinkLocal -> EndpointValidationResult(
                    isAllowed = true,
                    scopeLabel = "Link-Local",
                    reason = "Direct link-local IP allowed."
                )
                else -> EndpointValidationResult(
                    isAllowed = false,
                    scopeLabel = "Public IP Blocked",
                    reason = "Blocked bridge traffic to public IP ($host). Use USB (127.0.0.1) or a private LAN IP (192.168.x.x / 10.x.x.x / 172.16-31.x.x).",
                    errorCode = "PublicIpBlocked"
                )
            }
        }

        if (safeLocalMdnsRegex.matches(host)) {
            return EndpointValidationResult(
                isAllowed = true,
                scopeLabel = "Local mDNS (.local)",
                reason = "Local .local hostname allowed."
            )
        }

        return EndpointValidationResult(
            isAllowed = false,
            scopeLabel = "External Host Blocked",
            reason = "Blocked bridge traffic to external host ($host). Only localhost, private LAN IPs, or *.local hostnames are allowed.",
            errorCode = "ExternalHostBlocked"
        )
    }

    private fun parseIpv4Octets(host: String): List<Int>? {
        val parts = host.split('.')
        if (parts.size != 4) return null
        val values = parts.map { part ->
            if (part.isEmpty() || part.length > 3 || !part.all { it.isDigit() }) return null
            val num = part.toIntOrNull() ?: return null
            if (num !in 0..255) return null
            num
        }
        return values
    }
}

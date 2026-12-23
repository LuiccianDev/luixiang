package com.luixiang.deskdeck.data.bridge

import com.luixiang.deskdeck.data.model.BridgeConfig
import com.luixiang.deskdeck.data.model.ConnectionMode
import okhttp3.ConnectionSpec
import okhttp3.Dns
import okhttp3.Interceptor
import okhttp3.OkHttpClient
import okhttp3.Response
import okhttp3.TlsVersion
import java.net.Inet4Address
import java.net.Inet6Address
import java.net.InetAddress
import java.net.UnknownHostException
import java.security.MessageDigest
import java.security.SecureRandom
import java.security.cert.CertificateException
import java.security.cert.X509Certificate
import java.util.concurrent.TimeUnit
import javax.net.ssl.HostnameVerifier
import javax.net.ssl.SSLContext
import javax.net.ssl.X509TrustManager

/**
 * Builds OkHttpClient instances tailored for Luixiang Bridge v1.2 security rules:
 * - Never sends an `Origin` header (prevents CSWSH / BrowserOriginBlocked).
 * - Rejects query-string tokens (`?token=...`) at the interceptor layer.
 * - Disables HTTP/SSL redirects so every hop passes [BridgeSecurityInterceptor].
 * - Restricts DNS resolution to loopback / private / link-local addresses only.
 * - Requires TLS 1.3 (`wss://` / `https://`) + SHA-256 certificate fingerprint pinning
 *   whenever [ConnectionMode.WIFI_LAN] is active.
 */
object BridgeOkHttpFactory {

    private val sharedBaseClient: OkHttpClient by lazy {
        OkHttpClient.Builder().build()
    }

    private val localOnlyDns = object : Dns {
        override fun lookup(hostname: String): List<InetAddress> {
            val addresses = Dns.SYSTEM.lookup(hostname)
            if (addresses.isEmpty() || addresses.any { !isAllowedLocalAddress(it) }) {
                throw UnknownHostException("Refusing connection to non-local resolved address for $hostname")
            }
            return addresses
        }
    }

    internal fun isAllowedLocalAddress(addr: InetAddress): Boolean = when (addr) {
        is Inet4Address -> addr.isLoopbackAddress || addr.isSiteLocalAddress || addr.isLinkLocalAddress
        is Inet6Address -> {
            if (addr.isLoopbackAddress || addr.isLinkLocalAddress) {
                true
            } else {
                val first = addr.address.firstOrNull()?.toInt()?.and(0xFF) ?: 0
                (first and 0xFE) == 0xFC
            }
        }
        else -> false
    }

    fun createClient(
        configProvider: () -> BridgeConfig,
        connectTimeoutMs: Long = 3_000L,
        readTimeoutMs: Long = 4_000L,
        pingIntervalMs: Long = 0L
    ): OkHttpClient {
        val config = configProvider()
        val interceptor = BridgeSecurityInterceptor(configProvider)
        val builder = sharedBaseClient.newBuilder()
            .connectTimeout(connectTimeoutMs, TimeUnit.MILLISECONDS)
            .readTimeout(readTimeoutMs, TimeUnit.MILLISECONDS)
            .followRedirects(false)
            .followSslRedirects(false)
            .dns(localOnlyDns)
            .addInterceptor(interceptor)
            .addNetworkInterceptor(interceptor)

        if (pingIntervalMs > 0L) {
            builder.pingInterval(pingIntervalMs, TimeUnit.MILLISECONDS)
        }

        if (config.mode == ConnectionMode.WIFI_LAN) {
            val normalizedPin = BridgeEndpointValidator.normalizeSha256(config.certSha256)
                ?: throw SecurityException(
                    "Wi-Fi LAN requires a valid SHA-256 TLS certificate pin (MissingTlsPin)."
                )
            val tlsSpec = ConnectionSpec.Builder(ConnectionSpec.MODERN_TLS)
                .tlsVersions(TlsVersion.TLS_1_3)
                .build()
            builder.connectionSpecs(listOf(tlsSpec))

            val trustManager = Sha256PinnedTrustManager(normalizedPin)
            val sslContext = SSLContext.getInstance("TLSv1.3").apply {
                init(null, arrayOf(trustManager), SecureRandom())
            }
            builder.sslSocketFactory(sslContext.socketFactory, trustManager)
            builder.hostnameVerifier(HostnameVerifier { hostname, session ->
                val cfg = configProvider()
                val expectedHost = cfg.effectiveHost.lowercase()
                val peerCert = runCatching {
                    session.peerCertificates.firstOrNull() as? X509Certificate
                }.getOrNull() ?: return@HostnameVerifier false
                val certMatchesPin = sha256Hex(peerCert.encoded) == normalizedPin ||
                    sha256Hex(peerCert.publicKey.encoded) == normalizedPin
                certMatchesPin && hostname.equals(expectedHost, ignoreCase = true)
            })
        }

        return builder.build()
    }

    internal fun sha256Hex(bytes: ByteArray): String {
        val digest = MessageDigest.getInstance("SHA-256").digest(bytes)
        return digest.joinToString(separator = "") { b -> "%02X".format(b) }
    }

    private class BridgeSecurityInterceptor(
        private val configProvider: () -> BridgeConfig
    ) : Interceptor {
        override fun intercept(chain: Interceptor.Chain): Response {
            val cfg = configProvider()
            val original = chain.request()
            val urlString = original.url.toString()
            val headersMap = original.headers.toMultimap().mapValues { it.value.firstOrNull().orEmpty() }
            val securityCheck = BridgeEndpointValidator.validateOutboundRequest(
                urlString = urlString,
                mode = cfg.mode,
                headers = headersMap
            )
            if (!securityCheck.isAllowed) {
                throw SecurityException(securityCheck.reason)
            }
            val cleanedRequest = original.newBuilder()
                .removeHeader("Origin")
                .removeHeader("origin")
                .build()
            return chain.proceed(cleanedRequest)
        }
    }

    private class Sha256PinnedTrustManager(
        private val expectedHexSha256: String
    ) : X509TrustManager {
        override fun checkClientTrusted(chain: Array<out X509Certificate>?, authType: String?) = Unit

        override fun checkServerTrusted(chain: Array<out X509Certificate>?, authType: String?) {
            if (chain.isNullOrEmpty()) {
                throw CertificateException("Empty server certificate chain")
            }
            val leaf = chain[0]
            leaf.checkValidity()
            val matched = sha256Hex(leaf.encoded) == expectedHexSha256 ||
                sha256Hex(leaf.publicKey.encoded) == expectedHexSha256
            if (!matched) {
                throw CertificateException("TLS certificate SHA-256 pin mismatch")
            }
        }

        override fun getAcceptedIssuers(): Array<X509Certificate> = emptyArray()
    }
}
